import { pushState, replaceState } from '$app/navigation';
import type { IGalleryItem } from '$lib/types';
import { queuePhoto } from '$lib/upload';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import { Gallery } from './Gallery.svelte.ts';

const auth = vi.hoisted(() => ({ allowed: true }));

vi.mock('$app/navigation', () => ({
	pushState: vi.fn(),
	replaceState: vi.fn()
}));

vi.mock('$lib/upload', () => ({
	queuePhoto: vi.fn()
}));

vi.mock('$lib/stores/authStore', async () => {
	const { writable } = await import('svelte/store');
	return {
		hasPermission: writable(() => auth.allowed)
	};
});

const mockedQueuePhoto = vi.mocked(queuePhoto);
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
		mockedQueuePhoto.mockReset();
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
		expect(mockedQueuePhoto).toHaveBeenCalledWith('123', file);
		expect(preventDefault).toHaveBeenCalledTimes(1);
	});

	test('queues every image in a multi-image drop', async () => {
		const first = photo('a.png');
		const second = photo('b.jpg', 'image/jpeg');
		const { event, preventDefault } = dragEvent([first, second]);
		const gallery = new Gallery();

		await gallery.handleDrop('123', event);

		expect(mockedQueuePhoto).toHaveBeenCalledTimes(2);
		expect(mockedQueuePhoto).toHaveBeenNthCalledWith(1, '123', first);
		expect(mockedQueuePhoto).toHaveBeenNthCalledWith(2, '123', second);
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
});
