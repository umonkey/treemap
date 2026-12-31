import { db, type IUpload, type UploadTarget } from './db';

export const UPLOADS_DIRECTORY = 'uploads';
export const OPFS_KEY_PREFIX = 'opfs:';
export const IDB_KEY_PREFIX = 'idb:';

const LOG_PREFIX = '[upload-storage]';

export interface StoredFileMetadata {
	name?: string;
	type?: string;
}

export interface UploadSaveSuccess {
	ok: true;
	key: string;
	uploadId: number;
	file: File;
}

export interface UploadSaveFailure {
	ok: false;
	file: File;
	error: unknown;
}

export type UploadSaveResult = UploadSaveSuccess | UploadSaveFailure;

export interface UploadStorage {
	readonly kind: 'opfs' | 'idb';
	saveMany(targetType: UploadTarget, targetId: string, files: File[]): Promise<UploadSaveResult[]>;
	read(key: string, metadata?: StoredFileMetadata): Promise<Blob | null>;
	remove(key: string): Promise<void>;
}

type StorageManagerWithDirectory = StorageManager & {
	getDirectory?: () => Promise<FileSystemDirectoryHandle>;
};

async function readBlobArrayBuffer(blob: Blob): Promise<ArrayBuffer> {
	if (typeof blob.arrayBuffer === 'function') {
		return blob.arrayBuffer();
	}

	return await new Promise<ArrayBuffer>((resolve, reject) => {
		const reader = new FileReader();
		reader.onload = () => resolve(reader.result as ArrayBuffer);
		reader.onerror = () => reject(reader.error ?? new Error('Failed to read the file'));
		reader.readAsArrayBuffer(blob);
	});
}

async function* readFileChunks(file: File): AsyncGenerator<Uint8Array<ArrayBuffer>> {
	if (typeof file.stream === 'function') {
		const reader = file.stream().getReader();

		try {
			while (true) {
				const { done, value } = await reader.read();
				if (done) {
					return;
				}

				if (value) {
					const chunk = new Uint8Array(value.byteLength);
					chunk.set(value);
					yield chunk;
				}
			}
		} finally {
			reader.releaseLock();
		}
	}

	yield new Uint8Array(await readBlobArrayBuffer(file));
}

/** Save a stable in-memory copy of a File (mobile File-invalidation workaround). */
export async function solidifyFile(file: File, name = file.name): Promise<File> {
	const buffer = await readBlobArrayBuffer(file);
	return new File([buffer], name, { type: file.type });
}

function isNotFoundError(error: unknown): boolean {
	return (
		typeof error === 'object' &&
		error !== null &&
		'name' in error &&
		(error as { name?: string }).name === 'NotFoundError'
	);
}

function createStorageId(): string {
	if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
		return crypto.randomUUID();
	}

	return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;
}

function baseRecord(targetType: UploadTarget, targetId: string, file: File) {
	return {
		target_type: targetType,
		target_id: targetId,
		status: 'pending' as const,
		thumbnail: undefined,
		created_at: Date.now(),
		retry_count: 0,
		file_id: null,
		progress: 0,
		stage: 'new' as const,
		file_name: file.name,
		file_type: file.type,
		file_size: file.size
	};
}

function stripPrefix(key: string, prefix: string): string | null {
	return key.startsWith(prefix) ? key.slice(prefix.length) : null;
}

async function getUploadsDirectory(create: boolean): Promise<FileSystemDirectoryHandle | null> {
	if (typeof navigator === 'undefined') {
		return null;
	}

	const storage = (navigator as Navigator & { storage?: StorageManagerWithDirectory }).storage;
	if (!storage || typeof storage.getDirectory !== 'function') {
		return null;
	}

	try {
		const root = await storage.getDirectory();
		if (!root || typeof root.getDirectoryHandle !== 'function') {
			return null;
		}

		return await root.getDirectoryHandle(UPLOADS_DIRECTORY, { create });
	} catch {
		return null;
	}
}

export class OpfsUploadStorage implements UploadStorage {
	readonly kind = 'opfs' as const;

	constructor(private readonly directory: FileSystemDirectoryHandle) {}

	async saveMany(
		targetType: UploadTarget,
		targetId: string,
		files: File[]
	): Promise<UploadSaveResult[]> {
		console.debug(`${LOG_PREFIX} opfs batch start`, {
			backend: 'opfs',
			targetType,
			targetId,
			fileCount: files.length
		});

		const results = await Promise.all(
			files.map((file) => this.saveFile(targetType, targetId, file))
		);
		const successCount = results.filter((result) => result.ok).length;
		const failureCount = results.length - successCount;

		console.debug(`${LOG_PREFIX} opfs batch result`, {
			backend: 'opfs',
			successCount,
			failureCount,
			fileCount: files.length
		});

		return results;
	}

	private async saveFile(
		targetType: UploadTarget,
		targetId: string,
		file: File
	): Promise<UploadSaveResult> {
		const id = createStorageId();
		const key = `${OPFS_KEY_PREFIX}${id}`;
		let created = false;

		try {
			const handle = await this.directory.getFileHandle(id, { create: true });
			created = true;

			const writable = await handle.createWritable();
			try {
				for await (const chunk of readFileChunks(file)) {
					await writable.write(chunk);
				}

				await writable.close();
			} catch (error) {
				try {
					await writable.abort();
				} catch {
					// The stream is already broken; surface the original write error.
				}

				throw error;
			}

			const uploadId = await db.uploads.add({
				...baseRecord(targetType, targetId, file),
				stored_file_id: key
			});

			if (uploadId === undefined) {
				throw new Error('Failed to create an upload queue record');
			}

			console.debug(`${LOG_PREFIX} opfs upload stored`, {
				key,
				uploadId,
				filename: file.name,
				size: file.size
			});

			return { ok: true, key, uploadId, file };
		} catch (error) {
			console.debug(`${LOG_PREFIX} opfs write failed`, {
				filename: file.name,
				error
			});

			if (created) {
				try {
					await this.directory.removeEntry(id);
				} catch {
					// The failed write may not have left a file behind.
				}
			}

			return { ok: false, file, error };
		}
	}

	async read(key: string, metadata?: StoredFileMetadata): Promise<Blob | null> {
		const id = stripPrefix(key, OPFS_KEY_PREFIX);
		if (id === null) {
			return null;
		}

		try {
			const handle = await this.directory.getFileHandle(id);
			const stored = await handle.getFile();
			const name = metadata?.name ?? stored.name ?? id;
			const type = metadata?.type ?? stored.type ?? '';

			return new File([stored], name, { type });
		} catch (error) {
			if (!isNotFoundError(error)) {
				console.error('Failed to read a stored upload file:', error);
			}

			return null;
		}
	}

	async remove(key: string): Promise<void> {
		const id = stripPrefix(key, OPFS_KEY_PREFIX);
		if (id === null) {
			return;
		}

		try {
			await this.directory.removeEntry(id);
			console.debug(`${LOG_PREFIX} opfs removed`, { key });
		} catch (error) {
			if (isNotFoundError(error)) {
				console.debug(`${LOG_PREFIX} opfs remove skipped, file missing`, { key });
			} else {
				console.error('Failed to remove a stored upload file:', error);
			}
		}
	}
}

export class IdbUploadStorage implements UploadStorage {
	readonly kind = 'idb' as const;

	async saveMany(
		targetType: UploadTarget,
		targetId: string,
		files: File[]
	): Promise<UploadSaveResult[]> {
		console.debug(`${LOG_PREFIX} idb batch start`, {
			backend: 'idb',
			targetType,
			targetId,
			fileCount: files.length
		});

		const results: UploadSaveResult[] = [];

		for (const file of files) {
			try {
				const image = await solidifyFile(file);
				const uploadId = await db.uploads.add({
					...baseRecord(targetType, targetId, file),
					image
				});

				if (uploadId === undefined) {
					throw new Error('Failed to create an upload queue record');
				}

				const key = `${IDB_KEY_PREFIX}${uploadId}`;
				console.debug(`${LOG_PREFIX} idb upload stored`, {
					key,
					uploadId,
					filename: file.name,
					size: file.size
				});

				results.push({ ok: true, key, uploadId, file });
			} catch (error) {
				console.debug(`${LOG_PREFIX} idb write failed`, {
					filename: file.name,
					error
				});
				results.push({ ok: false, file, error });
			}
		}

		const successCount = results.filter((result) => result.ok).length;
		const failureCount = results.length - successCount;
		console.debug(`${LOG_PREFIX} idb batch result`, {
			backend: 'idb',
			successCount,
			failureCount,
			fileCount: files.length
		});

		return results;
	}

	async read(key: string): Promise<Blob | null> {
		const rawId = stripPrefix(key, IDB_KEY_PREFIX);
		if (rawId === null) {
			return null;
		}

		const id = Number(rawId);
		if (!Number.isFinite(id)) {
			return null;
		}

		const record = await db.uploads.get(id);
		return record?.image ?? null;
	}

	async remove(): Promise<void> {
		// Inline IndexedDB bytes are removed together with their queue record.
	}
}

/**
 * Select the upload storage backend, preferring OPFS when its writable APIs
 * are available and falling back to the existing IndexedDB queue storage.
 */
export async function selectUploadStorage(): Promise<UploadStorage> {
	const directory = await getUploadsDirectory(true);

	if (
		directory &&
		typeof directory.getFileHandle === 'function' &&
		typeof directory.removeEntry === 'function'
	) {
		const proto =
			typeof FileSystemFileHandle !== 'undefined' ? FileSystemFileHandle.prototype : undefined;

		if (!proto || typeof proto.createWritable === 'function') {
			console.debug(`${LOG_PREFIX} backend selected`, { backend: 'opfs' });
			return new OpfsUploadStorage(directory);
		}

		console.debug(`${LOG_PREFIX} OPFS unavailable, falling back to IndexedDB`, {
			reason: 'createWritable unavailable'
		});
	} else if (!directory) {
		console.debug(`${LOG_PREFIX} OPFS unavailable, falling back to IndexedDB`, {
			reason: 'uploads directory unavailable'
		});
	} else {
		console.debug(`${LOG_PREFIX} OPFS unavailable, falling back to IndexedDB`, {
			reason: 'required directory APIs unavailable'
		});
	}

	console.debug(`${LOG_PREFIX} backend selected`, { backend: 'idb' });
	return new IdbUploadStorage();
}

export async function readStoredUpload(
	key: string,
	metadata?: StoredFileMetadata
): Promise<Blob | null> {
	if (key.startsWith(OPFS_KEY_PREFIX)) {
		const directory = await getUploadsDirectory(false);
		if (!directory) {
			return null;
		}

		return new OpfsUploadStorage(directory).read(key, metadata);
	}

	if (key.startsWith(IDB_KEY_PREFIX)) {
		return new IdbUploadStorage().read(key);
	}

	return null;
}

export async function removeStoredUpload(
	record: Pick<IUpload, 'stored_file_id'> | string
): Promise<void> {
	const key = typeof record === 'string' ? record : record.stored_file_id;
	if (!key || !key.startsWith(OPFS_KEY_PREFIX)) {
		return;
	}

	const directory = await getUploadsDirectory(false);
	if (!directory) {
		return;
	}

	await new OpfsUploadStorage(directory).remove(key);
}

/** Read the original bytes for a queue record from its recorded storage. */
export async function readUploadFile(record: IUpload): Promise<Blob | null> {
	if (record.stored_file_id) {
		const stored = await readStoredUpload(record.stored_file_id, {
			name: record.file_name,
			type: record.file_type
		});

		if (stored) {
			return stored;
		}
	}

	return record.image ?? null;
}
