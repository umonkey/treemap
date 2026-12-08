import { getEntityJournal } from '$lib/api/journal';
import type { IHistoryList, IResponse } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';
import { cleanup, render, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import JournalLog from './JournalLog.svelte';

vi.mock('$lib/api/journal', () => ({
	getEntityJournal: vi.fn()
}));

vi.mock('$lib/utils/onPageFocus', () => ({
	onPageFocus: vi.fn(() => () => {})
}));

const mockedGetEntityJournal = vi.mocked(getEntityJournal);
const mockedOnPageFocus = vi.mocked(onPageFocus);

describe('JournalLog', () => {
	let intersectionCallback: ((entries: IntersectionObserverEntry[]) => void) | undefined;

	beforeEach(() => {
		vi.clearAllMocks();
		mockedOnPageFocus.mockReturnValue(() => {});
		vi.stubGlobal(
			'IntersectionObserver',
			class {
				constructor(cb: (entries: IntersectionObserverEntry[]) => void) {
					intersectionCallback = cb;
				}
				observe = vi.fn();
				disconnect = vi.fn();
			}
		);
	});

	afterEach(() => {
		cleanup();
		vi.unstubAllGlobals();
	});

	it('fetches entity journal, populates users, and renders grouped timeline', async () => {
		mockedGetEntityJournal.mockResolvedValue({
			status: 200,
			data: {
				props: [
					{
						id: 'c1',
						name: 'state',
						value: 'alive',
						added_at: Date.UTC(2024, 5, 1, 10, 0, 0) / 1000,
						added_by: 'u1'
					},
					{
						id: 'c2',
						name: 'species',
						value: 'Acer',
						added_at: Date.UTC(2024, 5, 2, 12, 0, 0) / 1000,
						added_by: 'missing-user'
					}
				],
				users: [
					{
						id: 'u1',
						name: 'John Doe',
						email: 'john@example.com',
						picture: 'https://example.com/john.jpg',
						trees_count: 1,
						comments_count: 0,
						files_count: 0,
						last_active_at: 0
					}
				],
				next_cursor: null
			}
		});

		const { container } = render(JournalLog, {
			props: { entityType: 'tree', entityId: 'tree-1' }
		});

		await waitFor(() => {
			expect(container.querySelectorAll('.commit-item')).toHaveLength(2);
		});

		expect(mockedGetEntityJournal).toHaveBeenCalledWith('tree', 'tree-1', null);
		const items = container.querySelectorAll('.commit-item');
		expect(items[0]?.textContent?.replace(/\s+/g, ' ').trim()).toContain('Identified as Acer');
		expect(items[0]?.querySelector('.attribution')?.textContent?.trim()).toBe(
			'(unknown user) · 2024-06-02'
		);
		expect(items[1]?.textContent).toContain('Set "state" to "alive"');
		expect(items[1]?.querySelector('.attribution')?.textContent?.trim()).toBe(
			'John Doe · 2024-06-01'
		);
	});

	it('renders empty state when there are no changes', async () => {
		mockedGetEntityJournal.mockResolvedValue({
			status: 200,
			data: { props: [], users: [], next_cursor: null }
		});

		const { container } = render(JournalLog, {
			props: { entityType: 'water_source', entityId: 'water-1' }
		});

		await waitFor(() => {
			expect(container.textContent).toContain('No change history yet.');
		});
	});

	it('renders error state when initial fetch fails', async () => {
		mockedGetEntityJournal.mockResolvedValue({
			status: 500,
			error: { code: 'ServerError', description: 'boom' }
		} as IResponse<IHistoryList>);

		const { container } = render(JournalLog, {
			props: { entityType: 'tree', entityId: 'tree-1' }
		});

		await waitFor(() => {
			expect(container.textContent).toContain('Error loading the change history: boom');
		});
	});

	it('supports infinite scroll pagination and deduplicates by change id', async () => {
		mockedGetEntityJournal
			.mockResolvedValueOnce({
				status: 200,
				data: {
					props: [
						{
							id: 'c1',
							name: 'species',
							value: 'Acer',
							added_at: Date.UTC(2024, 5, 2, 12, 0, 0) / 1000,
							added_by: 'u1'
						}
					],
					users: [],
					next_cursor: 'cursor-1'
				}
			})
			.mockResolvedValueOnce({
				status: 200,
				data: {
					props: [
						{
							id: 'c1',
							name: 'species',
							value: 'Acer',
							added_at: Date.UTC(2024, 5, 2, 12, 0, 0) / 1000,
							added_by: 'u1'
						},
						{
							id: 'c2',
							name: 'height',
							value: '5',
							added_at: Date.UTC(2024, 5, 1, 12, 0, 0) / 1000,
							added_by: 'u1'
						}
					],
					users: [],
					next_cursor: null
				}
			});

		const { container } = render(JournalLog, {
			props: { entityType: 'tree', entityId: 'tree-1' }
		});

		await waitFor(() => {
			expect(container.querySelectorAll('.commit-item')).toHaveLength(1);
		});

		intersectionCallback?.([{ isIntersecting: true } as IntersectionObserverEntry]);

		await waitFor(() => {
			expect(mockedGetEntityJournal).toHaveBeenCalledTimes(2);
			expect(container.querySelectorAll('.commit-item')).toHaveLength(2);
		});

		expect(mockedGetEntityJournal).toHaveBeenNthCalledWith(2, 'tree', 'tree-1', 'cursor-1');
	});

	it('reloads on page focus', async () => {
		let focusCallback: (() => void) | undefined;
		mockedOnPageFocus.mockImplementation((cb) => {
			focusCallback = cb;
			return () => {};
		});

		mockedGetEntityJournal
			.mockResolvedValueOnce({
				status: 200,
				data: {
					props: [
						{
							id: 'c1',
							name: 'species',
							value: 'Acer',
							added_at: Date.UTC(2024, 5, 1, 12, 0, 0) / 1000,
							added_by: 'u1'
						}
					],
					users: [],
					next_cursor: null
				}
			})
			.mockResolvedValueOnce({
				status: 200,
				data: {
					props: [
						{
							id: 'c2',
							name: 'height',
							value: '10',
							added_at: Date.UTC(2024, 5, 2, 12, 0, 0) / 1000,
							added_by: 'u1'
						},
						{
							id: 'c1',
							name: 'species',
							value: 'Acer',
							added_at: Date.UTC(2024, 5, 1, 12, 0, 0) / 1000,
							added_by: 'u1'
						}
					],
					users: [],
					next_cursor: null
				}
			});

		const { container } = render(JournalLog, {
			props: { entityType: 'tree', entityId: 'tree-1' }
		});

		await waitFor(() => {
			expect(container.querySelectorAll('.commit-item')).toHaveLength(1);
		});

		focusCallback?.();

		await waitFor(() => {
			expect(mockedGetEntityJournal).toHaveBeenCalledTimes(2);
			expect(container.querySelectorAll('.commit-item')).toHaveLength(2);
		});
	});
});
