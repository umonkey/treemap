import { hasLike, likeEntity, unlikeEntity } from '$lib/api/likes';
import { checkLike, like, unlike } from '$lib/likes';
import { isAuthenticated } from '$lib/stores/authStore';
import { isLiked, likeKey, likeStore } from '$lib/stores/likeStore';
import { get } from 'svelte/store';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/likes', () => ({
	hasLike: vi.fn(),
	likeEntity: vi.fn(),
	unlikeEntity: vi.fn()
}));

const mockedHasLike = vi.mocked(hasLike);
const mockedLikeEntity = vi.mocked(likeEntity);
const mockedUnlikeEntity = vi.mocked(unlikeEntity);

const mockAuthenticated = { value: true };

vi.mock('$lib/stores/authStore', () => ({
	isAuthenticated: {
		subscribe: (run: (value: boolean) => void) => {
			run(mockAuthenticated.value);
			return () => {};
		}
	}
}));

describe('likes', () => {
	beforeEach(() => {
		likeStore.set({});
		mockAuthenticated.value = true;
		vi.clearAllMocks();
	});

	it('keys likeStore by entityType:entityId without collisions', () => {
		expect(likeKey('tree', '42')).toBe('tree:42');
		expect(likeKey('user', '42')).toBe('user:42');

		likeStore.set({ 'tree:42': true });

		const check = get(isLiked);
		expect(check('tree', '42')).toBe(true);
		expect(check('user', '42')).toBe(false);
		expect(check('water', '42')).toBe(false);
	});

	it('checkLike skips when unauthenticated', async () => {
		mockAuthenticated.value = false;

		await checkLike('tree', '10');

		expect(mockedHasLike).not.toHaveBeenCalled();
		expect(get(likeStore)).toEqual({});
		expect(get(isAuthenticated)).toBe(false);
	});

	it('checkLike fetches via hasLike and caches the result', async () => {
		mockedHasLike.mockResolvedValueOnce(true);

		await checkLike('user', '99');
		await checkLike('user', '99');

		expect(mockedHasLike).toHaveBeenCalledTimes(1);
		expect(mockedHasLike).toHaveBeenCalledWith('user', '99');
		expect(get(likeStore)).toEqual({ 'user:99': true });
		expect(get(isLiked)('user', '99')).toBe(true);
	});

	it('checkLike caches false when entity is not liked', async () => {
		mockedHasLike.mockResolvedValueOnce(false);

		await checkLike('tree', '7');
		await checkLike('tree', '7');

		expect(mockedHasLike).toHaveBeenCalledTimes(1);
		expect(get(likeStore)).toEqual({ 'tree:7': false });
		expect(get(isLiked)('tree', '7')).toBe(false);
	});

	it('like updates likeStore on success and ignores errors', async () => {
		mockedLikeEntity.mockResolvedValueOnce({ status: 204 });

		await like('user', '5');
		expect(mockedLikeEntity).toHaveBeenCalledWith('user', '5');
		expect(get(isLiked)('user', '5')).toBe(true);

		mockedLikeEntity.mockResolvedValueOnce({
			status: 404,
			error: { code: 'not_found', description: 'Not found' }
		});
		await like('user', '6');
		expect(get(isLiked)('user', '6')).toBe(false);
	});

	it('unlike updates likeStore on success and ignores errors', async () => {
		likeStore.set({ 'tree:1': true, 'tree:2': true });
		mockedUnlikeEntity.mockResolvedValueOnce({ status: 204 });

		await unlike('tree', '1');
		expect(mockedUnlikeEntity).toHaveBeenCalledWith('tree', '1');
		expect(get(isLiked)('tree', '1')).toBe(false);

		mockedUnlikeEntity.mockResolvedValueOnce({
			status: 500,
			error: { code: 'server_error', description: 'Error' }
		});
		await unlike('tree', '2');
		expect(get(isLiked)('tree', '2')).toBe(true);
	});
});
