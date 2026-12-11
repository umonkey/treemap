import { getRecentPhotos } from '$lib/api/photos';
import { locale as photosLocale } from '$lib/components/photos/photos.lang';
import type { IPhotoFeed, ITreeFile } from '$lib/types';
import { formatDateShort } from '$lib/utils/strings';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte.ts';

vi.mock('$app/navigation', () => ({
	pushState: vi.fn(),
	replaceState: vi.fn()
}));

vi.mock('$lib/api/photos', () => ({
	getRecentPhotos: vi.fn()
}));

const mockedGetRecentPhotos = vi.mocked(getRecentPhotos);

const file = (overrides: Partial<ITreeFile> = {}): ITreeFile => ({
	id: '1',
	added_at: 1700000000,
	added_by: 'u1',
	urls: { small: '/small/1.jpg', large: '/large/1.jpg' },
	...overrides
});

const feed = (files: ITreeFile[], next_cursor?: string | null): IPhotoFeed => ({
	files,
	next_cursor
});

describe('updates photos PageState', () => {
	beforeEach(() => {
		mockedGetRecentPhotos.mockReset();
		window.location.hash = '';
	});

	it('maps the localized ai category to the slide label', async () => {
		mockedGetRecentPhotos.mockResolvedValueOnce({
			status: 200,
			data: feed([
				file({ id: 'a', ai_category: 'whole_tree' }),
				file({ id: 'b', ai_category: null }),
				file({ id: 'c', ai_category: 'custom_tag' })
			])
		});

		const state = new PageState();
		await state.load();

		expect(state.slides).toHaveLength(3);
		expect(state.slides[0].label).toBe(photosLocale.categoryLabel('whole_tree'));
		expect(state.slides[1].label).toBe('');
		expect(state.slides[2].label).toBe('custom_tag');
		expect(state.slides[0].small).toBe('/small/1.jpg');
		expect(state.slides[0].description).toBe(formatDateShort(1700000000));
		expect(state.error).toBe(false);
	});

	it('passes the cursor to the second page', async () => {
		mockedGetRecentPhotos
			.mockResolvedValueOnce({
				status: 200,
				data: feed([file({ id: 'a' })], 'cursor-1')
			})
			.mockResolvedValueOnce({
				status: 200,
				data: feed([file({ id: 'b' })], null)
			});

		const state = new PageState();

		await state.load();
		await state.load();

		expect(mockedGetRecentPhotos).toHaveBeenNthCalledWith(1, { limit: 24, cursor: null });
		expect(mockedGetRecentPhotos).toHaveBeenNthCalledWith(2, {
			limit: 24,
			cursor: 'cursor-1'
		});
		expect(state.slides.map((slide) => slide.id)).toEqual(['a', 'b']);
		expect(state.hasMore).toBe(false);
	});

	it('skips duplicate ids across pages', async () => {
		mockedGetRecentPhotos
			.mockResolvedValueOnce({
				status: 200,
				data: feed([file({ id: 'a' }), file({ id: 'b' })], 'cursor-1')
			})
			.mockResolvedValueOnce({
				status: 200,
				data: feed([file({ id: 'b' }), file({ id: 'c' })], null)
			});

		const state = new PageState();

		await state.load();
		await state.load();

		expect(state.slides.map((slide) => slide.id)).toEqual(['a', 'b', 'c']);
	});

	it('sets the error state on a non-200 response', async () => {
		mockedGetRecentPhotos.mockResolvedValueOnce({
			status: 403,
			data: undefined,
			error: { code: 'forbidden', description: 'Forbidden' }
		});

		const state = new PageState();
		await state.load();

		expect(state.error).toBe(true);
		expect(state.slides).toEqual([]);
		expect(state.loading).toBe(false);
	});

	it('does not request another page when the feed is exhausted', async () => {
		mockedGetRecentPhotos.mockResolvedValueOnce({
			status: 200,
			data: feed([file({ id: 'a' })], undefined)
		});

		const state = new PageState();

		await state.load();
		await state.handleLoadMore();

		expect(mockedGetRecentPhotos).toHaveBeenCalledTimes(1);
	});

	it('reloads after reset', async () => {
		mockedGetRecentPhotos
			.mockResolvedValueOnce({ status: 200, data: feed([file({ id: 'a' })], null) })
			.mockResolvedValueOnce({ status: 200, data: feed([file({ id: 'a' })], null) });

		const state = new PageState();

		await state.load();
		state.reset();

		expect(state.slides).toEqual([]);
		expect(state.cursor).toBeNull();
		expect(state.hasMore).toBe(true);

		await state.load();

		expect(mockedGetRecentPhotos).toHaveBeenCalledTimes(2);
		expect(state.slides.map((slide) => slide.id)).toEqual(['a']);
	});
});
