import { pushState, replaceState } from '$app/navigation';
import { getPhotos } from '$lib/api/photos';
import type { IGalleryItem, ITreeFile } from '$lib/types';
import { processUploadQueue, queuePhoto } from '$lib/upload';
import { formatDateShort } from '$lib/utils/strings';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import { Gallery } from './Gallery.svelte.ts';

const auth = vi.hoisted(() => ({ allowed: true }));
const users = vi.hoisted(() => ({ byId: new Map<string, { id: string; name: string }>() }));

vi.mock('$app/navigation', () => ({
	pushState: vi.fn(),
	replaceState: vi.fn()
}));

vi.mock('$lib/api/photos', () => ({
	getPhotos: vi.fn()
}));

vi.mock('$lib/upload', () => ({
	queuePhoto: vi.fn(),
	processUploadQueue: vi.fn()
}));

vi.mock('$lib/stores/authStore', async () => {
	const { writable } = await import('svelte/store');
	return {
		hasPermission: writable(() => auth.allowed)
	};
});

vi.mock('$lib/stores/userStore', async () => {
	const { writable } = await import('svelte/store');
	return {
		getUser: writable((id: string) => users.byId.get(id))
	};
});

const mockedGetPhotos = vi.mocked(getPhotos);
const mockedQueuePhoto = vi.mocked(queuePhoto);
const mockedProcessUploadQueue = vi.mocked(processUploadQueue);
const mockedPushState = vi.mocked(pushState);
const mockedReplaceState = vi.mocked(replaceState);

const slide = (id: string): IGalleryItem => ({
	id,
	small: `/small/${id}.jpg`,
	large: `/large/${id}.jpg`,
	label: `Label ${id}`,
	description: `Desc ${id}`
});

const photo = (name = 'photo.png', type = 'image/png') => new File(['x'], name, { type });

const dragEvent = (files: File[] = [], types: string[] = ['Files']) => {
	const preventDefault = vi.fn();

	return {
		event: {
			dataTransfer: { files, types, dropEffect: '' },
			preventDefault
		} as unknown as DragEvent,
		preventDefault
	};
};

describe('Gallery', () => {
	beforeEach(() => {
		auth.allowed = true;
		users.byId.clear();
		mockedGetPhotos.mockReset();
		mockedQueuePhoto.mockReset();
		mockedProcessUploadQueue.mockReset();
		mockedPushState.mockReset();
		mockedReplaceState.mockReset();
		window.location.hash = '';
	});

	test('queues an image dropped onto the gallery', async () => {
		const file = photo();
		const { event, preventDefault } = dragEvent([file]);
		const gallery = new Gallery();

		await gallery.handleDrop('123', event);

		expect(mockedQueuePhoto).toHaveBeenCalledTimes(1);
		expect(mockedQueuePhoto).toHaveBeenCalledWith('tree', '123', file);
		expect(preventDefault).toHaveBeenCalledTimes(1);
	});

	test('queues every image in a multi-image drop', async () => {
		const first = photo('a.png');
		const second = photo('b.jpg', 'image/jpeg');
		const { event, preventDefault } = dragEvent([first, second]);
		const gallery = new Gallery();

		await gallery.handleDrop('123', event);

		expect(mockedQueuePhoto).toHaveBeenCalledTimes(2);
		expect(mockedQueuePhoto).toHaveBeenNthCalledWith(1, 'tree', '123', first);
		expect(mockedQueuePhoto).toHaveBeenNthCalledWith(2, 'tree', '123', second);
		expect(preventDefault).toHaveBeenCalledTimes(1);
	});

	test('ignores non-image files', async () => {
		const { event } = dragEvent([photo('doc.pdf', 'application/pdf')]);
		const gallery = new Gallery();

		await gallery.handleDrop('123', event);

		expect(mockedQueuePhoto).not.toHaveBeenCalled();
	});

	test('does nothing without the tree:edit permission', async () => {
		auth.allowed = false;
		const { event, preventDefault } = dragEvent([photo()]);
		const gallery = new Gallery();

		await gallery.handleDrop('123', event);

		expect(mockedQueuePhoto).not.toHaveBeenCalled();
		expect(preventDefault).not.toHaveBeenCalled();
	});

	test('tracks the drag state with a depth counter', () => {
		const gallery = new Gallery();
		const first = dragEvent().event;
		const second = dragEvent().event;

		expect(gallery.dragging).toBe(false);

		gallery.handleDragEnter(first);
		gallery.handleDragEnter(second);
		expect(gallery.dragging).toBe(true);

		// Leaving once only decrements the depth; the highlight stays until every
		// entered child has been left.
		gallery.handleDragLeave();
		expect(gallery.dragging).toBe(true);

		gallery.handleDragLeave();
		expect(gallery.dragging).toBe(false);
	});

	test('resets the drag state when a drop happens', async () => {
		const gallery = new Gallery();

		gallery.handleDragEnter(dragEvent().event);
		expect(gallery.dragging).toBe(true);

		await gallery.handleDrop('123', dragEvent([photo()]).event);
		expect(gallery.dragging).toBe(false);
	});

	test('ignores non-file drags', () => {
		const gallery = new Gallery();
		const { event, preventDefault } = dragEvent([], []);

		gallery.handleDragOver(event);
		gallery.handleDragEnter(event);

		expect(preventDefault).not.toHaveBeenCalled();
		expect(gallery.dragging).toBe(false);
	});

	test('highlights on dragover when dragenter had no file types', () => {
		const gallery = new Gallery();

		// Firefox can report an empty types list on the first dragenter.
		const enter = dragEvent([], []).event;
		gallery.handleDragEnter(enter);
		expect(gallery.dragging).toBe(false);

		const over = dragEvent().event;
		gallery.handleDragOver(over);

		expect(gallery.dragging).toBe(true);
	});

	test('does not highlight on a non-file dragover', () => {
		const gallery = new Gallery();
		const { event, preventDefault } = dragEvent([], []);

		gallery.handleDragOver(event);

		expect(preventDefault).not.toHaveBeenCalled();
		expect(gallery.dragging).toBe(false);
	});

	test('openViewer sets selected and calls pushState with #photo=<id>', () => {
		const gallery = new Gallery();
		const item = slide('42');

		gallery.openViewer(item);

		expect(gallery.selected).toEqual(item);
		expect(mockedPushState).toHaveBeenCalledTimes(1);
		expect(mockedPushState).toHaveBeenCalledWith('#photo=42', {});
	});

	test('selectViewer updates selected and calls replaceState with #photo=<id>', () => {
		const gallery = new Gallery();
		const first = slide('1');
		const second = slide('2');

		gallery.openViewer(first);
		gallery.selectViewer(second);

		expect(gallery.selected).toEqual(second);
		expect(mockedReplaceState).toHaveBeenCalledTimes(1);
		expect(mockedReplaceState).toHaveBeenCalledWith('#photo=2', {});
	});

	test('closeViewer clears selected and calls history.back() when opened in-app', () => {
		const backSpy = vi.spyOn(window.history, 'back').mockImplementation(() => {});
		const gallery = new Gallery();
		const item = slide('42');

		gallery.openViewer(item);
		gallery.closeViewer();

		expect(gallery.selected).toBeNull();
		expect(backSpy).toHaveBeenCalledTimes(1);
		backSpy.mockRestore();
	});

	test('watchHash opens matching slide on popstate/hashchange and closes when hash is cleared', () => {
		const gallery = new Gallery();
		const first = slide('10');
		const second = slide('20');
		gallery.slides = [first, second];

		const stop = gallery.watchHash();

		window.location.hash = '#photo=20';
		window.dispatchEvent(new Event('popstate'));
		expect(gallery.selected).toEqual(second);

		window.location.hash = '#photo=10';
		window.dispatchEvent(new Event('hashchange'));
		expect(gallery.selected).toEqual(first);

		window.location.hash = '';
		window.dispatchEvent(new Event('popstate'));
		expect(gallery.selected).toBeNull();

		stop();
	});

	test('uses localized ai_category for preview label while keeping upload date for ImageViewer', async () => {
		const timestamp = 1700000000;
		const expectedDate = formatDateShort(timestamp);
		users.byId.set('u1', { id: 'u1', name: 'Alice' });

		const files: ITreeFile[] = [
			{
				id: 'f1',
				added_at: timestamp,
				added_by: 'u1',
				ai_category: 'whole_tree',
				urls: { small: '/s1.jpg', large: '/l1.jpg' }
			},
			{
				id: 'f2',
				added_at: timestamp,
				ai_category: null,
				urls: { small: '/s2.jpg', large: '/l2.jpg' }
			},
			{
				id: 'f3',
				added_at: timestamp,
				ai_category: 'custom_tag',
				urls: { small: '/s3.jpg', large: '/l3.jpg' }
			}
		];

		mockedGetPhotos.mockResolvedValue({ status: 200, data: files });

		const gallery = new Gallery();
		await gallery.reload('123', '');

		expect(mockedGetPhotos).toHaveBeenCalledWith('tree', '123');
		expect(gallery.slides).toHaveLength(3);

		expect(gallery.slides[0].label).toBe('Whole tree');
		expect(gallery.slides[0].dateLabel).toBe(expectedDate);
		expect(gallery.slides[0].authorName).toBe('Alice');

		expect(gallery.slides[1].label).toBe('');
		expect(gallery.slides[1].description).toBe(expectedDate);

		expect(gallery.slides[2].label).toBe('custom_tag');
		expect(gallery.slides[2].description).toBe(expectedDate);
	});

	test('loads water files when configured for a water source', async () => {
		const files: ITreeFile[] = [
			{
				id: 'f1',
				added_at: 1700000000,
				added_by: 'u1',
				urls: { small: '/s1.jpg', large: '/l1.jpg' }
			}
		];

		users.byId.set('u1', { id: 'u1', name: 'Alice' });
		mockedGetPhotos.mockResolvedValue({ status: 200, data: files });

		const gallery = new Gallery();
		gallery.configure('water');
		await gallery.reload('water-1', '');

		expect(mockedGetPhotos).toHaveBeenCalledWith('water', 'water-1');
		expect(gallery.slides).toHaveLength(1);
		expect(gallery.slides[0].authorName).toBe('Alice');
	});

	test('loads alert files when configured for an alert', async () => {
		const files: ITreeFile[] = [
			{
				id: 'f1',
				added_at: 1700000000,
				added_by: 'u1',
				urls: { small: '/s1.jpg', large: '/l1.jpg' }
			}
		];

		users.byId.set('u1', { id: 'u1', name: 'Alice' });
		mockedGetPhotos.mockResolvedValue({ status: 200, data: files });

		const gallery = new Gallery();
		gallery.configure('alert');
		await gallery.reload('alert-1', '');

		expect(mockedGetPhotos).toHaveBeenCalledWith('alert', 'alert-1');
		expect(gallery.slides).toHaveLength(1);
		expect(gallery.slides[0].authorName).toBe('Alice');
	});

	test('startUpload triggers processUploadQueue', () => {
		const gallery = new Gallery();

		gallery.startUpload();

		expect(mockedProcessUploadQueue).toHaveBeenCalledTimes(1);
	});

	test('queues water uploads with the water target', async () => {
		const file = photo();
		const { event } = dragEvent([file]);
		const gallery = new Gallery();
		gallery.configure('water');

		await gallery.handleDrop('water-1', event);

		expect(mockedQueuePhoto).toHaveBeenCalledWith('water', 'water-1', file);
	});

	test('honours an explicit canUpload override over the permission', async () => {
		auth.allowed = true;
		const { event, preventDefault } = dragEvent([photo()]);
		const gallery = new Gallery();
		gallery.configure('water', false);

		await gallery.handleDrop('water-1', event);

		expect(mockedQueuePhoto).not.toHaveBeenCalled();
		expect(preventDefault).not.toHaveBeenCalled();
	});
});
