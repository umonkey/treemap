import { goto } from '$app/navigation';
import { getObservations } from '$lib/api/observations';
import { getTree } from '$lib/api/trees';
import { routes } from '$lib/routes';
import type { IObservation, IResponse, ISingleTree } from '$lib/types';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import { TreeLayoutState } from './layout.svelte.ts';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

vi.mock('$lib/api/trees', () => ({
	getTree: vi.fn()
}));

vi.mock('$lib/api/observations', () => ({
	getObservations: vi.fn()
}));

const mockedGoto = vi.mocked(goto);
const mockedGetTree = vi.mocked(getTree);
const mockedGetObservations = vi.mocked(getObservations);

const makeObservation = (treeId: string): IObservation => ({
	id: `obs-${treeId}`,
	tree_id: treeId,
	created_at: 0,
	created_by: 'user-1',
	bark_damage: true,
	dry_branches: false,
	leaking: false,
	root_damage: false,
	open_roots: false,
	bug_holes: false,
	topping: false,
	fungal_bodies: false,
	vfork: false,
	cavities: false,
	vines: false,
	inclined: false,
	nests: false,
	nesting_boxes: false
});

describe('TreeLayoutState', () => {
	beforeEach(() => {
		mockedGoto.mockClear();
		mockedGetTree.mockReset();
		mockedGetObservations.mockReset();
	});

	test('handleClose(true) navigates home from the tree root', async () => {
		const logic = new TreeLayoutState();
		logic.id = '123';

		await logic.handleClose(true);

		expect(mockedGoto).toHaveBeenCalledWith(routes.home());
	});

	test('handleClose(false) navigates to the tree root from another tab', async () => {
		const logic = new TreeLayoutState();
		logic.id = '123';

		await logic.handleClose(false);

		expect(mockedGoto).toHaveBeenCalledWith(routes.treeDetails('123'));
	});

	test('handleClose does nothing without an id', async () => {
		const logic = new TreeLayoutState();

		await logic.handleClose(false);

		expect(mockedGoto).not.toHaveBeenCalled();
	});

	test('handleSearch navigates to the search results', async () => {
		const logic = new TreeLayoutState();

		await logic.handleSearch('oak');

		expect(mockedGoto).toHaveBeenCalledWith(routes.searchQuery('oak'));
	});

	test('handleInput stores the query', () => {
		const logic = new TreeLayoutState();

		logic.handleInput('oak');

		expect(logic.query).toBe('oak');
	});

	test('reload loads observations in parallel with tree', async () => {
		const obs = makeObservation('tree-1');
		mockedGetTree.mockResolvedValue({
			status: 200,
			data: { id: 'tree-1', lat: 40, lon: 44 } as ISingleTree
		});
		mockedGetObservations.mockResolvedValue({
			status: 200,
			data: obs
		});

		const logic = new TreeLayoutState();
		logic.observations = makeObservation('old');

		logic.reload('tree-1');
		expect(logic.observations).toBeNull();

		await vi.waitFor(() => {
			expect(logic.observations).toEqual(obs);
		});
		expect(mockedGetObservations).toHaveBeenCalledWith('tree-1');
	});

	test('reload resets observations to null on non-200 response', async () => {
		mockedGetTree.mockResolvedValue({
			status: 200,
			data: { id: 'tree-1', lat: 40, lon: 44 } as ISingleTree
		});
		mockedGetObservations.mockResolvedValue({ status: 404 });

		const logic = new TreeLayoutState();
		logic.observations = makeObservation('old');

		logic.reload('tree-1');

		await vi.waitFor(() => {
			expect(mockedGetObservations).toHaveBeenCalledWith('tree-1');
		});
		expect(logic.observations).toBeNull();
	});

	test('reload ignores stale observations response when id changes', async () => {
		let resolveFirst!: (value: IResponse<IObservation>) => void;
		const firstPromise = new Promise<IResponse<IObservation>>((resolve) => {
			resolveFirst = resolve;
		});
		const secondObs = makeObservation('tree-2');

		mockedGetTree.mockResolvedValue({
			status: 200,
			data: { id: 'tree-2', lat: 40, lon: 44 } as ISingleTree
		});
		mockedGetObservations.mockReturnValueOnce(firstPromise);
		mockedGetObservations.mockResolvedValueOnce({ status: 200, data: secondObs });

		const logic = new TreeLayoutState();
		logic.reload('tree-1');
		logic.reload('tree-2');

		await vi.waitFor(() => {
			expect(logic.observations).toEqual(secondObs);
		});

		resolveFirst({ status: 200, data: makeObservation('tree-1') });
		await Promise.resolve();

		expect(logic.observations).toEqual(secondObs);
	});
});
