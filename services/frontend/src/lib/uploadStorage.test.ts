import { db } from '$lib/db';
import {
	IdbUploadStorage,
	OPFS_KEY_PREFIX,
	OpfsUploadStorage,
	selectUploadStorage
} from '$lib/uploadStorage';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';

const originalStorage = Object.getOwnPropertyDescriptor(navigator, 'storage');

function setNavigatorStorage(value: unknown) {
	Object.defineProperty(navigator, 'storage', { value, configurable: true });
}

interface StoredEntry {
	bytes: Uint8Array<ArrayBuffer>;
	name: string;
	type: string;
}

const notFound = (name: string) => {
	const error = new Error(`NotFoundError: ${name}`);
	error.name = 'NotFoundError';
	return error;
};

class MemoryDirectory {
	readonly files = new Map<string, StoredEntry>();
	readonly events: string[] = [];
	failWritesWith: string | null = null;
	beforeWrite: (() => Promise<void>) | null = null;

	async getFileHandle(name: string, options?: { create?: boolean }) {
		this.events.push(`getFileHandle:${name}`);

		if (!this.files.has(name)) {
			if (!options?.create) {
				throw notFound(name);
			}

			this.files.set(name, { bytes: new Uint8Array(0), name: '', type: '' });
		}

		return {
			createWritable: async () => {
				const chunks: Uint8Array<ArrayBuffer>[] = [];

				return {
					write: async (chunk: Uint8Array<ArrayBuffer>) => {
						if (this.beforeWrite) {
							await this.beforeWrite();
						}

						const bytes = new Uint8Array(chunk.byteLength);
						bytes.set(chunk);
						const text = new TextDecoder().decode(bytes);

						if (this.failWritesWith && text.includes(this.failWritesWith)) {
							throw new Error('disk full');
						}

						chunks.push(bytes);
						this.events.push(`write:${name}`);
					},
					close: async () => {
						const total = chunks.reduce((sum, chunk) => sum + chunk.byteLength, 0);
						const bytes = new Uint8Array(total);
						let offset = 0;

						for (const chunk of chunks) {
							bytes.set(chunk, offset);
							offset += chunk.byteLength;
						}

						this.files.set(name, { bytes, name, type: '' });
						this.events.push(`close:${name}`);
					},
					abort: async () => {
						this.events.push(`abort:${name}`);
					}
				};
			},
			getFile: async () => {
				const entry = this.files.get(name);
				if (!entry) {
					throw notFound(name);
				}

				return new File([entry.bytes], entry.name || name, { type: entry.type });
			}
		};
	}

	async removeEntry(name: string) {
		this.events.push(`removeEntry:${name}`);

		if (!this.files.has(name)) {
			throw notFound(name);
		}

		this.files.delete(name);
	}
}

function mockOpfs(directory: MemoryDirectory) {
	const root = {
		getDirectoryHandle: vi.fn(async (name: string) => {
			if (name !== 'uploads') {
				throw notFound(name);
			}

			return directory as unknown as FileSystemDirectoryHandle;
		})
	};

	setNavigatorStorage({
		getDirectory: vi.fn(async () => root as unknown as FileSystemDirectoryHandle)
	});
}

const file = (content: string, name = 'photo.jpg', type = 'image/jpeg') =>
	new File([content], name, { type });

const readText = (blob: Blob) =>
	new Promise<string>((resolve, reject) => {
		const reader = new FileReader();
		reader.onload = () => resolve(reader.result as string);
		reader.onerror = () => reject(reader.error ?? new Error('Failed to read blob'));
		reader.readAsText(blob);
	});

beforeEach(async () => {
	await db.uploads.clear();
});

afterEach(async () => {
	if (originalStorage) {
		Object.defineProperty(navigator, 'storage', originalStorage);
	} else {
		Reflect.deleteProperty(navigator, 'storage');
	}

	await db.uploads.clear();
});

describe('selectUploadStorage', () => {
	test('prefers OPFS when the storage directory and writable APIs are available', async () => {
		const directory = new MemoryDirectory();
		mockOpfs(directory);

		const storage = await selectUploadStorage();

		expect(storage.kind).toBe('opfs');
	});

	test('falls back to IndexedDB when OPFS is unavailable', async () => {
		setNavigatorStorage(undefined);

		const storage = await selectUploadStorage();

		expect(storage.kind).toBe('idb');
	});

	test('falls back to IndexedDB when OPFS initialization fails', async () => {
		setNavigatorStorage({
			getDirectory: vi.fn().mockRejectedValue(new Error('OPFS unavailable'))
		});

		const storage = await selectUploadStorage();

		expect(storage.kind).toBe('idb');
	});

	test('falls back to IndexedDB when writable directory APIs are missing', async () => {
		setNavigatorStorage({
			getDirectory: vi.fn(async () => ({
				getDirectoryHandle: vi.fn(async () => ({ getFileHandle: vi.fn() }))
			}))
		});

		const storage = await selectUploadStorage();

		expect(storage.kind).toBe('idb');
	});
});

describe('OpfsUploadStorage', () => {
	test('starts all OPFS writes before awaiting any of them', async () => {
		const directory = new MemoryDirectory();
		let waiting = 0;
		let release!: () => void;
		const barrier = new Promise<void>((resolve) => {
			release = resolve;
		});

		directory.beforeWrite = async () => {
			waiting += 1;
			if (waiting < 3) {
				await barrier;
			}
		};

		const storage = new OpfsUploadStorage(directory as unknown as FileSystemDirectoryHandle);
		const saving = storage.saveMany('tree', 'tree-1', [
			file('one', 'one.jpg'),
			file('two', 'two.jpg'),
			file('three', 'three.jpg')
		]);

		await vi.waitFor(() => expect(waiting).toBe(3));
		release();

		const results = await saving;
		expect(results.every((result) => result.ok)).toBe(true);
	});

	test('returns per-file outcomes and keeps failed writes out of the queue', async () => {
		const directory = new MemoryDirectory();
		directory.failWritesWith = 'fail-me';
		const storage = new OpfsUploadStorage(directory as unknown as FileSystemDirectoryHandle);

		const results = await storage.saveMany('tree', 'tree-1', [
			file('good-1', 'one.jpg'),
			file('fail-me', 'bad.jpg'),
			file('good-2', 'three.jpg')
		]);

		expect(results).toHaveLength(3);
		expect(results[0].ok).toBe(true);
		expect(results[1].ok).toBe(false);
		expect(results[2].ok).toBe(true);

		if (results[0].ok && results[2].ok) {
			expect(results[0].key.startsWith(OPFS_KEY_PREFIX)).toBe(true);
			expect(results[2].key.startsWith(OPFS_KEY_PREFIX)).toBe(true);
		}

		const records = await db.uploads.toArray();
		expect(records).toHaveLength(2);
		expect(records.every((record) => record.image === undefined)).toBe(true);
		expect(records.every((record) => record.stored_file_id?.startsWith(OPFS_KEY_PREFIX))).toBe(
			true
		);
		expect(records.map((record) => record.file_name).sort()).toEqual(['one.jpg', 'three.jpg']);
		expect(records[0].file_type).toBe('image/jpeg');
		expect(records[0].file_size).toBeGreaterThan(0);
		expect(directory.files.size).toBe(2);
	});

	test('commits the queue record only after the OPFS file is closed', async () => {
		const directory = new MemoryDirectory();
		const storage = new OpfsUploadStorage(directory as unknown as FileSystemDirectoryHandle);
		const originalGetFileHandle = directory.getFileHandle.bind(directory);

		vi.spyOn(directory, 'getFileHandle').mockImplementation(async (name, options) => {
			const handle = await originalGetFileHandle(name, options);
			const originalCreateWritable = handle.createWritable;

			return {
				...handle,
				createWritable: async () => {
					const writable = await originalCreateWritable();

					return {
						...writable,
						close: async () => {
							throw new Error('close failed');
						}
					};
				}
			};
		});

		const [result] = await storage.saveMany('tree', 'tree-1', [file('photo')]);

		expect(result.ok).toBe(false);
		expect(await db.uploads.count()).toBe(0);
	});

	test('reads OPFS bytes using the stored name and type and handles missing files', async () => {
		const directory = new MemoryDirectory();
		mockOpfs(directory);
		const storage = new OpfsUploadStorage(directory as unknown as FileSystemDirectoryHandle);

		const [result] = await storage.saveMany('tree', 'tree-1', [
			file('stored-content', 'original.jpg', 'image/jpeg')
		]);

		expect(result.ok).toBe(true);
		if (!result.ok) return;

		const stored = await storage.read(result.key, { name: 'renamed.png', type: 'image/png' });
		expect(stored).toBeInstanceOf(File);
		expect(stored?.type).toBe('image/png');
		expect((stored as File).name).toBe('renamed.png');
		expect(await readText(stored as Blob)).toBe('stored-content');

		await expect(
			storage.read('opfs:missing', { name: 'x', type: 'image/jpeg' })
		).resolves.toBeNull();
		await expect(storage.remove('opfs:missing')).resolves.toBeUndefined();

		await storage.remove(result.key);
		expect(directory.files.size).toBe(0);
	});
});

describe('IdbUploadStorage', () => {
	test('preserves the inline image queue path and returns per-file keys', async () => {
		const storage = new IdbUploadStorage();
		const results = await storage.saveMany('tree', 'tree-1', [
			file('first', 'one.jpg'),
			file('second', 'two.png', 'image/png')
		]);

		expect(results).toHaveLength(2);
		expect(results.every((result) => result.ok)).toBe(true);

		if (!results[0].ok || !results[1].ok) return;

		expect(results[0].key).toBe(`idb:${results[0].uploadId}`);
		expect(results[1].key).toBe(`idb:${results[1].uploadId}`);

		const records = await db.uploads.toArray();
		expect(records).toHaveLength(2);
		expect(records.every((record) => record.image !== undefined)).toBe(true);
		expect(records.every((record) => record.stored_file_id === undefined)).toBe(true);

		const stored = await storage.read(results[0].key);
		expect(stored).not.toBeNull();
	});
});
