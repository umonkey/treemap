import { goto } from '$app/navigation';
import { downloadSearchTreesCSV, searchTrees } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { DEFAULT_TREE } from '$lib/constants';
import { routes } from '$lib/routes';
import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
import { mapMode } from '$lib/stores/mapMode.svelte';
import { mapStore } from '$lib/stores/mapStore.svelte';
import { searchStore } from '$lib/stores/searchStore.svelte';
import { saveBlob } from '$lib/utils/download';
import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import Page from './+page.svelte';
import { PageState } from './page.svelte.ts';

const { bus } = vi.hoisted(() => {
	const listeners = new Map<string, Set<(event: unknown) => void>>();
	return {
		bus: {
			on(type: string, handler: (event: unknown) => void) {
				let set = listeners.get(type);
				if (!set) {
					set = new Set();
					listeners.set(type, set);
				}
				set.add(handler);
			},
			off(type: string, handler: (event: unknown) => void) {
				listeners.get(type)?.delete(handler);
			},
			emit(type: string, event: unknown) {
				const set = listeners.get(type);
				if (set) {
					for (const h of set) {
						h(event);
					}
				}
			}
		}
	};
});

let mockUrl = new URL('http://localhost/search/results?query=oak');

vi.mock('$app/state', () => ({
	get page() {
		return {
			url: mockUrl
		};
	}
}));

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

vi.mock('$lib/api/trees', () => ({
	searchTrees: vi.fn(),
	downloadSearchTreesCSV: vi.fn()
}));

vi.mock('$lib/utils/download', () => ({
	saveBlob: vi.fn()
}));

vi.mock('$lib/buses/mapBus', () => ({
	mapBus: {
		emit: vi.fn((type, evt) => bus.emit(type, evt)),
		on: vi.fn((type, handler) => bus.on(type, handler)),
		off: vi.fn((type, handler) => bus.off(type, handler))
	}
}));

const mockedGoto = vi.mocked(goto);
const mockedSearchTrees = vi.mocked(searchTrees);
const mockedDownloadSearchTreesCSV = vi.mocked(downloadSearchTreesCSV);
const mockedSaveBlob = vi.mocked(saveBlob);
const mockedMapBusEmit = vi.mocked(mapBus.emit);
const mockedMapBusOn = vi.mocked(mapBus.on);
const mockedMapBusOff = vi.mocked(mapBus.off);

const resetMapLayerStore = () => {
	mapLayerStore.set({
		base: 'light',
		drone: false,
		alerts: true,
		panoramas: false,
		treeHints: false,
		water: true,
		genus: true,
		stickyPoints: false,
		center: false,
		missingHeight: false,
		missingDiameter: false,
		missingCircumference: false,
		missingObservations: false,
		missingPhotos: false
	});
};

describe('Search Results Page', () => {
	beforeEach(() => {
		mockedGoto.mockClear();
		mockedMapBusEmit.mockClear();
		mockedSearchTrees.mockReset();
		mockedDownloadSearchTreesCSV.mockReset();
		mockedSaveBlob.mockReset();
		resetMapLayerStore();
		searchStore.set(undefined);
		mapStore.set({
			center: { lat: 40.181389, lng: 44.514444 },
			zoom: 15,
			bearing: 0
		});
		mockUrl = new URL('http://localhost/search/results?query=oak');
	});

	afterEach(() => {
		cleanup();
	});

	test('renders header, search results count, species list and preview links with details', async () => {
		const user = userEvent.setup();
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [
					{
						...DEFAULT_TREE,
						id: 'tree1',
						species: 'Quercus robur',
						state: 'alive',
						height: 12,
						diameter: 8,
						circumference: 1.5,
						lat: 40.18,
						lon: 44.51
					},
					{
						...DEFAULT_TREE,
						id: 'tree2',
						species: 'Acer platanoides',
						state: 'dead',
						height: null,
						diameter: null,
						circumference: null,
						lat: 40.19,
						lon: 44.52
					}
				],
				users: []
			}
		});

		render(Page);

		expect(screen.getByText(/Search results/i)).toBeTruthy();
		expect(screen.queryByText('oak')).toBeNull();

		await waitFor(() => {
			expect(mockedSearchTrees).toHaveBeenCalledWith('oak', 15, undefined);
			expect(screen.getByText(/Search results \(2\)/i)).toBeTruthy();
			expect(searchStore.value).toBe('oak');
		});

		const list = screen.getByRole('list');
		expect(list).toBeTruthy();
		expect(list.tagName.toLowerCase()).toBe('ul');

		const items = screen.getAllByRole('listitem');
		expect(items).toHaveLength(2);

		const tree1Button = screen.getByRole('button', { name: /Quercus robur alive/i });
		expect(tree1Button).toBeTruthy();
		expect(tree1Button.getAttribute('aria-pressed')).toBe('false');
		expect(items[0].contains(tree1Button)).toBe(true);
		expect(items[0].querySelector('.result-dot')?.getAttribute('data-state')).toBe('alive');
		expect(items[0].classList.contains('selected')).toBe(false);

		const tree1Primary = items[0].querySelector('.result-primary');
		expect(tree1Primary?.textContent?.replace(/\s+/g, ' ').trim()).toBe('Quercus robur alive');
		const tree1Secondary = items[0].querySelector('.result-secondary');
		expect(tree1Secondary?.textContent?.trim()).toBe('H=12 m D=8 m C=150 cm');

		const tree2Button = screen.getByRole('button', { name: /Acer platanoides dead/i });
		expect(tree2Button).toBeTruthy();
		expect(tree2Button.getAttribute('aria-pressed')).toBe('false');
		expect(items[1].contains(tree2Button)).toBe(true);
		expect(items[1].querySelector('.result-dot')?.getAttribute('data-state')).toBe('dead');
		expect(items[1].classList.contains('selected')).toBe(false);

		const tree2Primary = items[1].querySelector('.result-primary');
		expect(tree2Primary?.textContent?.replace(/\s+/g, ' ').trim()).toBe('Acer platanoides dead');
		const tree2Secondary = items[1].querySelector('.result-secondary');
		expect(tree2Secondary?.textContent?.trim()).toBe('H=? D=? C=?');

		const previewLinks = screen.getAllByRole('link', { name: /Tree preview/i });
		expect(previewLinks).toHaveLength(2);
		expect(previewLinks[0].getAttribute('href')).toBe(routes.treeDetails('tree1'));
		expect(previewLinks[0].getAttribute('title')).toBe('Tree preview');
		expect(previewLinks[1].getAttribute('href')).toBe(routes.treeDetails('tree2'));
		expect(tree1Button.contains(previewLinks[0])).toBe(false);
		expect(previewLinks[0].contains(tree1Button)).toBe(false);

		// Clicking tree1 selects it
		await user.click(tree1Button);

		expect(mockedMapBusEmit).not.toHaveBeenCalledWith('move', expect.any(Object));
		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', { lat: 40.18, lng: 44.51 });
		expect(items[0].classList.contains('selected')).toBe(true);
		expect(tree1Button.getAttribute('aria-pressed')).toBe('true');
	});

	test('applies data-state to tree rows for all tree states', async () => {
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [
					{ ...DEFAULT_TREE, id: 'tree-alive', species: 'Tree Alive', state: 'alive' },
					{ ...DEFAULT_TREE, id: 'tree-error', species: 'Tree Error', state: 'error' },
					{ ...DEFAULT_TREE, id: 'tree-dead', species: 'Tree Dead', state: 'dead' },
					{ ...DEFAULT_TREE, id: 'tree-stump', species: 'Tree Stump', state: 'stump' },
					{ ...DEFAULT_TREE, id: 'tree-replaced', species: 'Tree Replaced', state: 'replaced' }
				],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/Search results \(5\)/i)).toBeTruthy();
		});

		const expectState = (species: string, state: string) => {
			const button = screen.getByRole('button', { name: new RegExp(species, 'i') });
			expect(button.closest('li')?.querySelector('.result-dot')?.getAttribute('data-state')).toBe(
				state
			);
		};

		expectState('Tree Alive', 'alive');
		expectState('Tree Error', 'error');
		expectState('Tree Dead', 'dead');
		expectState('Tree Stump', 'stump');
		expectState('Tree Replaced', 'replaced');
	});

	test('filters out placeholder items from the results list', async () => {
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [
					{ ...DEFAULT_TREE, id: 'tree1', species: 'Quercus robur', state: 'alive' },
					{ ...DEFAULT_TREE, id: 'tree2', species: 'Placeholder tree', state: 'placeholder' }
				],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(mockedSearchTrees).toHaveBeenCalledWith('oak', 15, undefined);
			expect(screen.getByText(/Search results \(1\)/i)).toBeTruthy();
		});

		const list = screen.getByRole('list');
		expect(list).toBeTruthy();
		expect(list.tagName.toLowerCase()).toBe('ul');

		const items = screen.getAllByRole('listitem');
		expect(items).toHaveLength(1);

		const tree1Button = screen.getByRole('button', { name: /Quercus robur alive/i });
		expect(tree1Button).toBeTruthy();
		expect(items[0].contains(tree1Button)).toBe(true);
		expect(screen.queryByRole('button', { name: /Placeholder tree/i })).toBeNull();
	});

	test('filters out gone items from the results list', async () => {
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [
					{ ...DEFAULT_TREE, id: 'tree1', species: 'Quercus robur', state: 'alive' },
					{ ...DEFAULT_TREE, id: 'tree2', species: 'Gone tree', state: 'gone' }
				],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/Search results \(1\)/i)).toBeTruthy();
		});

		expect(screen.queryByRole('button', { name: /Gone tree/i })).toBeNull();

		const tree1Button = screen.getByRole('button', { name: /Quercus robur alive/i });
		expect(tree1Button).toBeTruthy();
	});

	test('displays no results when search returns empty list', async () => {
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/No trees found/i)).toBeTruthy();
		});
	});

	test('handles empty query parameter', async () => {
		mockUrl = new URL('http://localhost/search/results');

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/No search query provided/i)).toBeTruthy();
			expect(mockedSearchTrees).not.toHaveBeenCalled();
		});
	});

	test('navigates back when close button is clicked', async () => {
		const user = userEvent.setup();
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [{ ...DEFAULT_TREE, id: 'tree1' }],
				users: []
			}
		});

		render(Page);

		const closeButton = screen.getByRole('button', { name: /^Cancel$/i });
		await user.click(closeButton);

		await waitFor(() => {
			expect(mockedGoto).toHaveBeenCalledWith(routes.home());
			expect(searchStore.value).toBeUndefined();
			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
		});
	});

	test('renders download button when trees are present, and not when empty', async () => {
		const user = userEvent.setup();
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [{ ...DEFAULT_TREE, id: 'tree1', species: 'Quercus robur' }],
				users: []
			}
		});
		mockedDownloadSearchTreesCSV.mockResolvedValueOnce({
			status: 200,
			data: new Blob(['csv'])
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByRole('button', { name: /Download CSV/i })).toBeTruthy();
		});

		await user.click(screen.getByRole('button', { name: /Download CSV/i }));

		await waitFor(() => {
			expect(mockedDownloadSearchTreesCSV).toHaveBeenCalledWith('oak', 15, undefined);
			expect(mockedSaveBlob).toHaveBeenCalledWith(expect.any(Blob), 'trees.csv');
		});

		cleanup();

		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/No trees found/i)).toBeTruthy();
			const downloadBtn = screen.queryByRole('button', { name: /Download CSV/i });
			expect(downloadBtn).toBeNull();
		});
	});

	test('handles API errors gracefully', async () => {
		mockedSearchTrees.mockResolvedValueOnce({
			status: 500,
			data: undefined,
			error: { code: 'SERVER_ERROR', description: 'Server error' }
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/No trees found/i)).toBeTruthy();
		});
	});

	test('reloads tree search when map zoom changes', async () => {
		mockedSearchTrees.mockResolvedValue({
			status: 200,
			data: {
				trees: [{ ...DEFAULT_TREE, id: 'tree1', species: 'Quercus robur' }],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(mockedSearchTrees).toHaveBeenCalledWith('oak', 15, undefined);
		});

		const newBounds = { n: 41, e: 45, s: 40, w: 44, zoom: 16 };
		mapBus.emit('bounds', newBounds);

		await waitFor(() => {
			expect(mockedSearchTrees).toHaveBeenCalledWith('oak', 16, newBounds);
		});
	});

	test('applies persisted missing filters to the search query', async () => {
		mapLayerStore.patch({ missingPhotos: true });

		mockedSearchTrees.mockResolvedValue({
			status: 200,
			data: {
				trees: [{ ...DEFAULT_TREE, id: 'tree1', species: 'Quercus robur' }],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(mockedSearchTrees).toHaveBeenCalledWith('oak no:photo', 15, undefined);
		});
	});

	test('emits pin event with tree coordinates when a tree item is clicked', async () => {
		const user = userEvent.setup();
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [
					{
						...DEFAULT_TREE,
						id: 'tree1',
						species: 'Quercus robur',
						state: 'alive',
						lat: 40.18,
						lon: 44.51
					}
				],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/Search results \(1\)/i)).toBeTruthy();
		});

		const tree1Button = screen.getByRole('button', { name: /Quercus robur alive/i });
		await user.click(tree1Button);

		expect(mockedMapBusEmit).not.toHaveBeenCalledWith('move', expect.any(Object));
		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', { lat: 40.18, lng: 44.51 });
		expect(tree1Button.closest('li')?.classList.contains('selected')).toBe(true);
		expect(tree1Button.getAttribute('aria-pressed')).toBe('true');

		const previewLink = screen.getByRole('link', { name: /Tree preview/i });
		expect(previewLink).toBeTruthy();
		expect(previewLink.getAttribute('href')).toBe(routes.treeDetails('tree1'));
	});

	test('supports keyboard navigation with Enter and Space keys', async () => {
		const user = userEvent.setup();
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [
					{
						...DEFAULT_TREE,
						id: 'tree1',
						species: 'Quercus robur',
						state: 'alive',
						lat: 40.18,
						lon: 44.51
					},
					{
						...DEFAULT_TREE,
						id: 'tree2',
						species: 'Acer platanoides',
						state: 'dead',
						lat: 40.19,
						lon: 44.52
					}
				],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/Search results \(2\)/i)).toBeTruthy();
		});

		const tree1Button = screen.getByRole('button', { name: /Quercus robur alive/i });
		const tree2Button = screen.getByRole('button', { name: /Acer platanoides dead/i });

		tree1Button.focus();
		await user.keyboard('{Enter}');

		expect(mockedMapBusEmit).not.toHaveBeenCalledWith('move', expect.any(Object));
		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', { lat: 40.18, lng: 44.51 });
		expect(tree1Button.closest('li')?.classList.contains('selected')).toBe(true);
		expect(tree1Button.getAttribute('aria-pressed')).toBe('true');

		tree2Button.focus();
		await user.keyboard(' ');

		expect(mockedMapBusEmit).not.toHaveBeenCalledWith('move', expect.any(Object));
		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', { lat: 40.19, lng: 44.52 });
		expect(tree2Button.closest('li')?.classList.contains('selected')).toBe(true);
		expect(tree1Button.closest('li')?.classList.contains('selected')).toBe(false);
		expect(tree1Button.getAttribute('aria-pressed')).toBe('false');
		expect(tree2Button.getAttribute('aria-pressed')).toBe('true');
	});

	test('renders preview as a separate link to tree details', async () => {
		mockedSearchTrees.mockResolvedValueOnce({
			status: 200,
			data: {
				trees: [
					{
						...DEFAULT_TREE,
						id: 'tree1',
						species: 'Quercus robur',
						state: 'alive',
						lat: 40.18,
						lon: 44.51
					}
				],
				users: []
			}
		});

		render(Page);

		await waitFor(() => {
			expect(screen.getByText(/Search results \(1\)/i)).toBeTruthy();
		});

		const tree1Button = screen.getByRole('button', { name: /Quercus robur alive/i });
		const previewLink = screen.getByRole('link', { name: /Tree preview/i });

		expect(previewLink).toBeTruthy();
		expect(previewLink.getAttribute('href')).toBe(routes.treeDetails('tree1'));
		expect(previewLink.getAttribute('aria-label')).toBe('Tree preview');
		expect(previewLink.getAttribute('title')).toBe('Tree preview');
		expect(tree1Button.contains(previewLink)).toBe(false);
		expect(previewLink.contains(tree1Button)).toBe(false);
	});

	describe('PageState', () => {
		test('selectTree sets selectedTreeId and emits map pin', () => {
			const state = new PageState();
			const tree = { ...DEFAULT_TREE, id: 'tree-123', lat: 40.18, lon: 44.51 };

			state.selectTree(tree);

			expect(state.selectedTreeId).toBe('tree-123');
			expect(mockedMapBusEmit).not.toHaveBeenCalledWith('move', expect.any(Object));
			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', { lat: 40.18, lng: 44.51 });
		});

		test('reload clears selectedTreeId on empty query', async () => {
			const state = new PageState();
			state.selectedTreeId = 'tree-123';

			await state.reload('   ');

			expect(state.selectedTreeId).toBeNull();
			expect(state.trees).toEqual([]);
			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
		});

		test('reload resets selectedTreeId if selected tree is not in new search results', async () => {
			const state = new PageState();
			state.selectedTreeId = 'tree-old';

			mockedSearchTrees.mockResolvedValueOnce({
				status: 200,
				data: {
					trees: [{ ...DEFAULT_TREE, id: 'tree-new', species: 'New tree' }],
					users: []
				}
			});

			await state.reload('oak');

			expect(state.selectedTreeId).toBeNull();
			expect(state.trees).toHaveLength(1);
			expect(state.trees[0].id).toBe('tree-new');
			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
		});

		test('reload preserves selectedTreeId if selected tree is present in new results', async () => {
			const state = new PageState();
			state.selectedTreeId = 'tree-1';

			mockedSearchTrees.mockResolvedValueOnce({
				status: 200,
				data: {
					trees: [
						{ ...DEFAULT_TREE, id: 'tree-1', species: 'Tree 1' },
						{ ...DEFAULT_TREE, id: 'tree-2', species: 'Tree 2' }
					],
					users: []
				}
			});

			await state.reload('oak');

			expect(state.selectedTreeId).toBe('tree-1');
			expect(state.trees).toHaveLength(2);
		});

		test('reload resets selectedTreeId on search error response and exception', async () => {
			const state = new PageState();
			state.selectedTreeId = 'tree-1';

			mockedSearchTrees.mockResolvedValueOnce({
				status: 500,
				data: undefined,
				error: { code: 'ERR', description: 'Error' }
			});

			await state.reload('oak');

			expect(state.selectedTreeId).toBeNull();
			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);

			state.selectedTreeId = 'tree-2';
			mockedSearchTrees.mockRejectedValueOnce(new Error('Network failure'));

			await state.reload('oak');

			expect(state.selectedTreeId).toBeNull();
			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
		});

		test('handleClose resets selectedTreeId and navigates to home', async () => {
			const state = new PageState();
			state.selectedTreeId = 'tree-1';

			await state.handleClose();

			expect(state.selectedTreeId).toBeNull();
			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
			expect(mockedGoto).toHaveBeenCalledWith(routes.home());
		});

		test('init sets mapMode to search and resets it to undefined on cleanup', () => {
			const state = new PageState();
			state.selectedTreeId = 'tree-1';

			const cleanup = state.init();
			expect(state.selectedTreeId).toBeNull();
			expect(mapMode.value).toBe('search');

			state.selectedTreeId = 'tree-2';
			cleanup();
			expect(state.selectedTreeId).toBeNull();
			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
			expect(mapMode.value).toBeUndefined();
		});

		test('initial search with unset bounds does not emit mapBus.fit', async () => {
			const state = new PageState();
			mockedSearchTrees.mockResolvedValueOnce({
				status: 200,
				data: {
					trees: [
						{ ...DEFAULT_TREE, id: 't1', lat: 40.1, lon: 44.5 },
						{ ...DEFAULT_TREE, id: 't2', lat: 40.2, lon: 44.6 }
					],
					users: []
				}
			});

			await state.reload('oak');

			expect(mockedSearchTrees).toHaveBeenCalledWith('oak', 15, undefined);
			expect(mockedMapBusEmit).not.toHaveBeenCalledWith('fit', expect.anything());
		});

		test('receiving mapBus bounds updates state.bounds and reloads search trees with those bounds', async () => {
			const state = new PageState();
			state.query = 'oak';
			mockedSearchTrees.mockResolvedValue({
				status: 200,
				data: {
					trees: [{ ...DEFAULT_TREE, id: 't1', lat: 40.1, lon: 44.5 }],
					users: []
				}
			});

			state.init();

			const newBounds = { n: 41, e: 45, s: 40, w: 44, zoom: 16 };
			mapBus.emit('bounds', newBounds);

			expect(state.bounds).toEqual(newBounds);
			expect(mockedSearchTrees).toHaveBeenCalledWith('oak', 16, newBounds);
		});

		test('cleanup unregisters mapBus.bounds listener', () => {
			const state = new PageState();
			const cleanup = state.init();

			expect(mockedMapBusOn).toHaveBeenCalledWith('bounds', state.handleBounds);

			cleanup();

			expect(mockedMapBusOff).toHaveBeenCalledWith('bounds', state.handleBounds);
		});

		test('download requests the CSV export and saves the blob', async () => {
			const state = new PageState();
			state.query = 'oak';
			state.bounds = { n: 41, e: 45, s: 40, w: 44 };
			const blob = new Blob(['csv']);
			mockedDownloadSearchTreesCSV.mockResolvedValueOnce({ status: 200, data: blob });

			await state.download();

			expect(mockedDownloadSearchTreesCSV).toHaveBeenCalledWith('oak', 15, {
				n: 41,
				e: 45,
				s: 40,
				w: 44
			});
			expect(mockedSaveBlob).toHaveBeenCalledWith(blob, 'trees.csv');
		});
	});
});
