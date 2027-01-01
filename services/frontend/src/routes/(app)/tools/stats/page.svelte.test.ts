import { getHeatMap, getTopUsers } from '$lib/api/stats';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$lib/api/stats', () => ({
	getHeatMap: vi.fn(),
	getTopUsers: vi.fn()
}));

const mockedGetHeatMap = vi.mocked(getHeatMap);
const mockedGetTopUsers = vi.mocked(getTopUsers);

describe('stats overview PageState', () => {
	beforeEach(() => {
		mockedGetHeatMap.mockReset();
		mockedGetTopUsers.mockReset();
	});

	it('loads heatmap and contributors', async () => {
		mockedGetHeatMap.mockResolvedValueOnce({
			status: 200,
			data: { heatmap: [{ date: '2026-12-31', value: 5 }] }
		});
		mockedGetTopUsers.mockResolvedValueOnce({
			status: 200,
			data: { users: [{ id: '1', name: 'Alice', picture: '', count: 7 }] }
		});

		const state = new PageState();
		await state.init();

		expect(state.heatmap).toEqual([{ date: '2026-12-31', value: 5 }]);
		expect(state.contributors).toHaveLength(1);
		expect(state.error).toBeUndefined();
		expect(state.loading).toBe(false);
	});

	it('keeps the first error when a request fails', async () => {
		const error = { code: 'Forbidden', description: 'Missing tree:read.' };
		mockedGetHeatMap.mockResolvedValueOnce({ status: 200, data: { heatmap: [] } });
		mockedGetTopUsers.mockResolvedValueOnce({ status: 403, error });

		const state = new PageState();
		await state.init();

		expect(state.error).toEqual(error);
		expect(state.contributors).toEqual([]);
		expect(state.loading).toBe(false);
	});
});
