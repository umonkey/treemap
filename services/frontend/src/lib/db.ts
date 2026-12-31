import Dexie, { type EntityTable } from 'dexie';

/**
 * Last completed step of an upload. Records written by older app versions have
 * no stage and must be treated as 'new'.
 */
export type UploadStage = 'new' | 'uploaded' | 'finished';

/** The kind of object a queued photo will be attached to. */
export type UploadTarget = 'tree' | 'water' | 'alert';

export interface IUpload {
	id?: number;
	target_type: UploadTarget;
	target_id: string;
	status: 'pending' | 'uploading' | 'completed' | 'failed';
	image?: Blob;
	thumbnail?: Blob;
	stored_file_id?: string;
	file_name?: string;
	file_type?: string;
	file_size?: number;
	created_at: number;
	retry_count: number;
	file_id: string | null;
	progress?: number;
	stage: UploadStage;
	permanently_failed?: boolean;
}

/** Shape of a queued record written before uploads became target-aware. */
interface LegacyUpload {
	tree_id?: string;
	target_type?: UploadTarget;
	target_id?: string;
}

const db = new Dexie('TreeMapUploads') as Dexie & {
	uploads: EntityTable<IUpload, 'id'>;
};

db.version(2).stores({
	uploads: '++id, tree_id, status, created_at'
});

db.version(3)
	.stores({
		uploads: '++id, target_type, target_id, status, created_at'
	})
	.upgrade(async (tx) => {
		await tx
			.table<LegacyUpload, number>('uploads')
			.toCollection()
			.modify((row) => {
				row.target_type = 'tree';
				row.target_id = row.tree_id ?? row.target_id ?? '';
				delete row.tree_id;
			});
	});

export async function getPendingCount(): Promise<number> {
	return await db.uploads.count();
}

export { db };
