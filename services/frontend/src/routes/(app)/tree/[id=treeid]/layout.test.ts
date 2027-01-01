import { goto } from '$app/navigation';
import { getObservations } from '$lib/api/observations';
import { getTree } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { routes } from '$lib/routes';
import type { IObservation, IResponse, ISingleTree } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';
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

vi.mock('$lib/buses/mapBus', () => ({
	mapBus: {
		emit: vi.fn()
	}
}));

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

vi.mock('$lib/utils/onPageFocus', () => ({
	onPageFocus: vi.fn()
}));

const mockedGoto = vi.mocked(goto);
const mockedGetTree = vi.mocked(getTree);
const mockedGetObservations = vi.mocked(getObservations);
const mockedMapBusEmit = vi.mocked(mapBus.emit);
const mockedShowError = vi.mocked(showError);
const mockedOnPageFocus = vi.mocked(onPageFocus);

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
		mockedMapBusEmit.mockClear();
		mockedShowError.mockClear();
		mockedOnPageFocus.mockReset();
	});

	test('handleClose navigates to the home page', async () => {
		const logic = new TreeLayoutState();

		await logic.handleClose();

		expect(mockedGoto).toHaveBeenCalledOnce();
		expect(mockedGoto).toHaveBeenCalledWith(routes.home());
	});

	test('handleClose on a tree tab route navigates to the home page', async () => {
		const logic = new TreeLayoutState();
		logic.id = '42';

		await logic.handleClose(routes.treeHistory('42'));

		expect(mockedGoto).toHaveBeenCalledOnce();
		expect(mockedGoto).toHaveBeenCalledWith(routes.home());
	});

	test('handleClose on tree editing forms navigates to the tree details page', async () => {
		for (const path of [
			routes.treeEdit('42'),
			routes.treeEditSpecies('42'),
			routes.treeHeight('42'),
			routes.treeDiameter('42'),
			routes.treeCircumference('42'),
			routes.treeDead('42'),
			routes.treeDelete('42'),
			routes.treeReplace('42'),
			routes.treeMove('42')
		]) {
			mockedGoto.mockClear();
			const logic = new TreeLayoutState();
			logic.id = '42';

			await logic.handleClose(path);

			expect(mockedGoto).toHaveBeenCalledOnce();
			expect(mockedGoto).toHaveBeenCalledWith(routes.treeDetails('42'));
		}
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

	test('reload handles 404 without calling showError', async () => {
		const error = { code: 'TreeNotFound', description: 'Tree not found' };
		mockedGetTree.mockResolvedValue({ status: 404, error });
		mockedGetObservations.mockResolvedValue({ status: 404 });

		const logic = new TreeLayoutState();
		logic.response = { id: 'old-tree', lat: 40, lon: 44 } as ISingleTree;

		logic.reload('missing-tree');

		await vi.waitFor(() => {
			expect(logic.loading).toBe(false);
		});

		expect(logic.statusCode).toBe(404);
		expect(logic.error).toEqual(error);
		expect(logic.response).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('reload handles non-404 errors and calls showError', async () => {
		const error = { code: 'ServerError', description: 'Internal server error' };
		mockedGetTree.mockResolvedValue({ status: 500, error });
		mockedGetObservations.mockResolvedValue({ status: 500 });

		const logic = new TreeLayoutState();
		logic.reload('tree-1');

		await vi.waitFor(() => {
			expect(logic.loading).toBe(false);
		});

		expect(logic.statusCode).toBe(500);
		expect(logic.error).toEqual(error);
		expect(logic.response).toBeUndefined();
		expect(mockedShowError).toHaveBeenCalledOnce();
		expect(mockedShowError).toHaveBeenCalledWith('Internal server error');
	});

	test('reload clears previous response and statusCode immediately', () => {
		mockedGetTree.mockReturnValue(new Promise(() => {}));
		mockedGetObservations.mockReturnValue(new Promise(() => {}));

		const logic = new TreeLayoutState();
		logic.response = { id: 'old-tree', lat: 40, lon: 44 } as ISingleTree;
		logic.statusCode = 200;
		logic.error = { code: 'OldError', description: 'Old error' };

		logic.reload('tree-2');

		expect(logic.response).toBeUndefined();
		expect(logic.statusCode).toBeUndefined();
		expect(logic.error).toBeUndefined();
		expect(logic.loading).toBe(true);
	});

	test('reload ignores stale getTree response when id changes', async () => {
		let resolveFirst!: (value: IResponse<ISingleTree>) => void;
		const firstPromise = new Promise<IResponse<ISingleTree>>((resolve) => {
			resolveFirst = resolve;
		});
		const secondTree = { id: 'tree-2', lat: 40, lon: 44 } as ISingleTree;

		mockedGetTree.mockReturnValueOnce(firstPromise);
		mockedGetTree.mockResolvedValueOnce({ status: 200, data: secondTree });
		mockedGetObservations.mockResolvedValue({ status: 404 });

		const logic = new TreeLayoutState();
		logic.reload('tree-1');
		logic.reload('tree-2');

		await vi.waitFor(() => {
			expect(logic.response).toEqual(secondTree);
		});

		resolveFirst({
			status: 500,
			error: { code: 'ServerError', description: 'Stale error' }
		});
		await Promise.resolve();

		expect(logic.response).toEqual(secondTree);
		expect(logic.statusCode).toBe(200);
		expect(logic.error).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('reload with silent: true preserves state, updates data and pin on 200, and skips move', async () => {
		const initialTree = { id: 'tree-1', lat: 40, lon: 44 } as ISingleTree;
		const updatedTree = { id: 'tree-1', lat: 40.5, lon: 44.5 } as ISingleTree;
		const initialObs = makeObservation('tree-1');
		const updatedObs = { ...initialObs, dry_branches: true };

		mockedGetTree.mockResolvedValue({ status: 200, data: updatedTree });
		mockedGetObservations.mockResolvedValue({ status: 200, data: updatedObs });

		const logic = new TreeLayoutState();
		logic.id = 'tree-1';
		logic.response = initialTree;
		logic.observations = initialObs;
		logic.statusCode = 200;

		logic.reload('tree-1', { silent: true });

		expect(logic.loading).toBe(false);
		expect(logic.response).toEqual(initialTree);
		expect(logic.observations).toEqual(initialObs);
		expect(logic.statusCode).toBe(200);

		await vi.waitFor(() => {
			expect(logic.response).toEqual(updatedTree);
			expect(logic.observations).toEqual(updatedObs);
		});

		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', { lat: 40.5, lng: 44.5 });
		expect(mockedMapBusEmit).not.toHaveBeenCalledWith('move', expect.anything());
	});

	test('reload with silent: true preserves existing state and suppresses showError on non-200', async () => {
		const initialTree = { id: 'tree-1', lat: 40, lon: 44 } as ISingleTree;
		const initialObs = makeObservation('tree-1');

		mockedGetTree.mockResolvedValue({
			status: 500,
			error: { code: 'ServerError', description: 'Internal server error' }
		});
		mockedGetObservations.mockResolvedValue({ status: 500 });

		const logic = new TreeLayoutState();
		logic.id = 'tree-1';
		logic.response = initialTree;
		logic.observations = initialObs;
		logic.statusCode = 200;

		logic.reload('tree-1', { silent: true });

		await vi.waitFor(() => {
			expect(mockedGetTree).toHaveBeenCalledWith('tree-1');
			expect(mockedGetObservations).toHaveBeenCalledWith('tree-1');
		});

		expect(logic.loading).toBe(false);
		expect(logic.response).toEqual(initialTree);
		expect(logic.observations).toEqual(initialObs);
		expect(logic.statusCode).toBe(200);
		expect(logic.error).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('init registers onPageFocus silent reload and cleans up focus listener and pin', async () => {
		const cleanupFocus = vi.fn();
		let focusCallback: (() => void) | undefined;
		mockedOnPageFocus.mockImplementation((cb) => {
			focusCallback = cb;
			return cleanupFocus;
		});
		mockedGetTree.mockResolvedValue({
			status: 200,
			data: { id: 'tree-1', lat: 40, lon: 44 } as ISingleTree
		});
		mockedGetObservations.mockResolvedValue({
			status: 200,
			data: makeObservation('tree-1')
		});

		const logic = new TreeLayoutState();
		const cleanup = logic.init();

		expect(mockedOnPageFocus).toHaveBeenCalledOnce();

		// No id yet -> no reload
		focusCallback?.();
		expect(mockedGetTree).not.toHaveBeenCalled();

		// Loading in progress -> no reload
		logic.id = 'tree-1';
		logic.loading = true;
		focusCallback?.();
		expect(mockedGetTree).not.toHaveBeenCalled();

		// Ready -> silent reload
		logic.loading = false;
		focusCallback?.();

		await vi.waitFor(() => {
			expect(mockedGetTree).toHaveBeenCalledWith('tree-1');
			expect(mockedGetObservations).toHaveBeenCalledWith('tree-1');
		});
		expect(mockedMapBusEmit).not.toHaveBeenCalledWith('move', expect.anything());

		cleanup();
		expect(cleanupFocus).toHaveBeenCalledOnce();
		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
	});
});
