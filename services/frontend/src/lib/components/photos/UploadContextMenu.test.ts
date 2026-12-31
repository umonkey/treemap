import { menuBus } from '$lib/buses/menuBus';
import { db, type IUpload } from '$lib/db';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { UploadContextMenuLogic } from './UploadContextMenu.svelte.ts';

const originalStorage = Object.getOwnPropertyDescriptor(navigator, 'storage');

function useOpfsDirectory(directory: unknown) {
	const root = {
		getDirectoryHandle: vi.fn(async () => directory as FileSystemDirectoryHandle)
	};

	Object.defineProperty(navigator, 'storage', {
		value: {
			getDirectory: vi.fn(async () => root as unknown as FileSystemDirectoryHandle)
		},
		configurable: true
	});
}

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

describe('UploadContextMenuLogic', () => {
	test('deletes the queue record before removing its stored OPFS file', async () => {
		const createdId = await db.uploads.add({
			target_type: 'tree',
			target_id: 'tree-1',
			status: 'pending',
			stored_file_id: 'opfs:manual-key',
			file_name: 'photo.jpg',
			file_type: 'image/jpeg',
			file_size: 4,
			created_at: Date.now(),
			retry_count: 0,
			file_id: null,
			progress: 0,
			stage: 'new'
		});

		if (createdId === undefined) {
			throw new Error('Failed to create an upload queue record');
		}

		const uploadId = createdId;
		const files = new Map([['manual-key', new File(['data'], 'manual-key')]]);
		const events: string[] = [];
		let recordAtRemove: IUpload | undefined;

		useOpfsDirectory({
			async removeEntry(key: string) {
				events.push('remove');
				recordAtRemove = await db.uploads.get(uploadId);
				files.delete(key);
			}
		});

		const logic = new UploadContextMenuLogic();
		const stop = logic.subscribe();

		menuBus.emit('showUpload', { uploadId });
		expect(logic.open).toBe(true);

		await logic.handleDelete();
		stop();

		expect(logic.open).toBe(false);
		expect(await db.uploads.get(uploadId)).toBeUndefined();
		expect(recordAtRemove).toBeUndefined();
		expect(events).toEqual(['remove']);
		expect(files.size).toBe(0);
	});
});
