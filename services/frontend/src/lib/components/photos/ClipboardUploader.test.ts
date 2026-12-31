import { queuePhotos } from '$lib/upload';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import { ClipboardUploader } from './ClipboardUploader.svelte.ts';

const auth = vi.hoisted(() => ({ allowed: true }));

vi.mock('$lib/upload', () => ({
	queuePhotos: vi.fn()
}));

vi.mock('$lib/stores/authStore.svelte', () => ({
	authStore: { hasPermission: () => auth.allowed }
}));

const mockedQueuePhotos = vi.mocked(queuePhotos);

const photo = (name = 'photo.png', type = 'image/png') => new File(['x'], name, { type });

interface FakeItem {
	kind: string;
	type: string;
	file: File | null;
}

const paste = (items: FakeItem[]) => {
	const preventDefault = vi.fn();
	const event = {
		clipboardData: {
			items: items.map((item) => ({
				kind: item.kind,
				type: item.type,
				getAsFile: () => item.file
			}))
		},
		preventDefault
	} as unknown as ClipboardEvent;

	return { event, preventDefault };
};

describe('ClipboardUploader', () => {
	beforeEach(() => {
		auth.allowed = true;
		mockedQueuePhotos.mockReset();
	});

	test('queues an image pasted from the clipboard', async () => {
		const file = photo();
		const { event, preventDefault } = paste([{ kind: 'file', type: 'image/png', file }]);
		const logic = new ClipboardUploader();

		await logic.handlePaste('tree', '123', event);

		expect(mockedQueuePhotos).toHaveBeenCalledTimes(1);
		expect(mockedQueuePhotos).toHaveBeenCalledWith('tree', '123', [file]);
		expect(preventDefault).toHaveBeenCalledTimes(1);
	});

	test('queues every image in a multi-image paste in one batch', async () => {
		const first = photo('a.png');
		const second = photo('b.jpg', 'image/jpeg');
		const { event, preventDefault } = paste([
			{ kind: 'file', type: 'image/png', file: first },
			{ kind: 'file', type: 'image/jpeg', file: second }
		]);
		const logic = new ClipboardUploader();

		await logic.handlePaste('tree', '123', event);

		expect(mockedQueuePhotos).toHaveBeenCalledTimes(1);
		expect(mockedQueuePhotos).toHaveBeenCalledWith('tree', '123', [first, second]);
		expect(preventDefault).toHaveBeenCalledTimes(1);
	});

	test('ignores text and non-image clipboard payloads', async () => {
		const { event, preventDefault } = paste([
			{ kind: 'string', type: 'text/plain', file: null },
			{ kind: 'file', type: 'application/pdf', file: photo('doc.pdf', 'application/pdf') }
		]);
		const logic = new ClipboardUploader();

		await logic.handlePaste('tree', '123', event);

		expect(mockedQueuePhotos).not.toHaveBeenCalled();
		expect(preventDefault).not.toHaveBeenCalled();
	});

	test('does nothing without the tree:edit permission', async () => {
		auth.allowed = false;
		const { event, preventDefault } = paste([{ kind: 'file', type: 'image/png', file: photo() }]);
		const logic = new ClipboardUploader();

		await logic.handlePaste('tree', '123', event);

		expect(mockedQueuePhotos).not.toHaveBeenCalled();
		expect(preventDefault).not.toHaveBeenCalled();
	});
});
