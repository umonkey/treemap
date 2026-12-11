import { goto } from '$app/navigation';
import { getWater } from '$lib/api/water';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { routes } from '$lib/routes';
import { userStore } from '$lib/stores/userStore.svelte';
import { waterStore } from '$lib/stores/waterStore.svelte';
import type { IResponse, IUser, IWaterSource } from '$lib/types';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import { WaterLayoutState } from './layout.svelte.ts';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

vi.mock('$lib/api/water', () => ({
	getWater: vi.fn()
}));

vi.mock('$lib/buses/mapBus', () => ({
	mapBus: {
		emit: vi.fn()
	}
}));

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

vi.mock('$lib/stores/userStore.svelte', () => ({
	userStore: {
		add: vi.fn()
	}
}));

const mockedGoto = vi.mocked(goto);
const mockedGetWater = vi.mocked(getWater);
const mockedMapBusEmit = vi.mocked(mapBus.emit);
const mockedShowError = vi.mocked(showError);
const mockedAddUsers = vi.mocked(userStore.add);

const makeUser = (id: string): IUser => ({
	id,
	name: `User ${id}`,
	email: `${id}@example.com`,
	picture: '',
	trees_count: 0,
	comments_count: 0,
	files_count: 0,
	last_active_at: 0
});

const makeWaterSource = (id: string, overrides: Partial<IWaterSource> = {}): IWaterSource => ({
	id,
	lat: 40.18,
	lon: 44.51,
	status: 'active',
	created_at: 100,
	created_by: 'user-1',
	updated_at: 200,
	...overrides
});

describe('WaterLayoutState', () => {
	beforeEach(() => {
		waterStore.clear();
		mockedGoto.mockClear();
		mockedGetWater.mockReset();
		mockedMapBusEmit.mockClear();
		mockedShowError.mockClear();
		mockedAddUsers.mockClear();
	});

	test('handleClose does nothing when id is undefined', async () => {
		const logic = new WaterLayoutState();

		await logic.handleClose(routes.waterDetails('42'));

		expect(mockedGoto).not.toHaveBeenCalled();
	});

	test('handleClose navigates to map route on details and tab routes', async () => {
		const logic = new WaterLayoutState();
		logic.id = '42';

		await logic.handleClose(routes.waterDetails('42'));
		await logic.handleClose(routes.waterHistory('42'));
		await logic.handleClose();

		expect(mockedGoto).toHaveBeenCalledTimes(3);
		expect(mockedGoto).toHaveBeenNthCalledWith(1, routes.map());
		expect(mockedGoto).toHaveBeenNthCalledWith(2, routes.map());
		expect(mockedGoto).toHaveBeenNthCalledWith(3, routes.map());
	});

	test('handleClose navigates to water details when on waterEdit or waterMove', async () => {
		const logic = new WaterLayoutState();
		logic.id = '42';

		await logic.handleClose(routes.waterEdit('42'));
		await logic.handleClose(routes.waterMove('42'));

		expect(mockedGoto).toHaveBeenCalledTimes(2);
		expect(mockedGoto).toHaveBeenNthCalledWith(1, routes.waterDetails('42'));
		expect(mockedGoto).toHaveBeenNthCalledWith(2, routes.waterDetails('42'));
	});

	test('reload clears previous state immediately and loads water source on 200', async () => {
		const users = [makeUser('user-1')];
		const source = makeWaterSource('water-1', { lat: 40.2, lon: 44.6, users });
		let resolveWater!: (value: IResponse<IWaterSource>) => void;
		mockedGetWater.mockReturnValue(
			new Promise((resolve) => {
				resolveWater = resolve;
			})
		);

		const logic = new WaterLayoutState();
		logic.id = 'old-water';
		logic.response = makeWaterSource('old-water');
		logic.statusCode = 500;
		logic.error = { code: 'OldError', description: 'Old error' };

		logic.reload('water-1');

		expect(logic.source).toBeUndefined();
		expect(logic.statusCode).toBeUndefined();
		expect(logic.error).toBeUndefined();
		expect(logic.loading).toBe(true);

		resolveWater({ status: 200, data: source });
		await vi.waitFor(() => {
			expect(logic.loading).toBe(false);
		});

		expect(logic.statusCode).toBe(200);
		expect(logic.source).toEqual(source);
		expect(mockedAddUsers).toHaveBeenCalledWith(users);
		expect(mockedMapBusEmit).toHaveBeenCalledWith('move', { lat: 40.2, lng: 44.6 });
	});

	test('reload handles 404 without calling showError', async () => {
		const error = { code: 'WaterNotFound', description: 'Water source not found' };
		mockedGetWater.mockResolvedValue({ status: 404, error });

		const logic = new WaterLayoutState();
		logic.id = 'old-water';
		logic.response = makeWaterSource('old-water');

		logic.reload('missing-water');

		await vi.waitFor(() => {
			expect(logic.loading).toBe(false);
		});

		expect(logic.statusCode).toBe(404);
		expect(logic.error).toEqual(error);
		expect(logic.source).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('reload handles non-404 errors and calls showError', async () => {
		const error = { code: 'ServerError', description: 'Internal server error' };
		mockedGetWater.mockResolvedValue({ status: 500, error });

		const logic = new WaterLayoutState();
		logic.reload('water-1');

		await vi.waitFor(() => {
			expect(logic.loading).toBe(false);
		});

		expect(logic.statusCode).toBe(500);
		expect(logic.error).toEqual(error);
		expect(logic.source).toBeUndefined();
		expect(mockedShowError).toHaveBeenCalledOnce();
		expect(mockedShowError).toHaveBeenCalledWith('Internal server error');
	});

	test('reload ignores stale response when id changes', async () => {
		let resolveFirst!: (value: IResponse<IWaterSource>) => void;
		const firstPromise = new Promise<IResponse<IWaterSource>>((resolve) => {
			resolveFirst = resolve;
		});
		const secondSource = makeWaterSource('water-2');

		mockedGetWater.mockReturnValueOnce(firstPromise);
		mockedGetWater.mockResolvedValueOnce({ status: 200, data: secondSource });

		const logic = new WaterLayoutState();
		logic.reload('water-1');
		logic.reload('water-2');

		await vi.waitFor(() => {
			expect(logic.source).toEqual(secondSource);
		});

		resolveFirst({
			status: 500,
			error: { code: 'ServerError', description: 'Stale error' }
		});
		await Promise.resolve();

		expect(logic.source).toEqual(secondSource);
		expect(logic.statusCode).toBe(200);
		expect(logic.error).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('reload with silent: true updates source and users on 200 without clearing state, setting loading, or moving map', async () => {
		const initialSource = makeWaterSource('water-1', { status: 'active' });
		const users = [makeUser('user-2')];
		const updatedSource = makeWaterSource('water-1', { status: 'broken', users });
		let resolveWater!: (value: IResponse<IWaterSource>) => void;
		mockedGetWater.mockReturnValue(
			new Promise((resolve) => {
				resolveWater = resolve;
			})
		);

		const logic = new WaterLayoutState();
		logic.id = 'water-1';
		logic.response = initialSource;
		logic.statusCode = 200;

		logic.reload('water-1', { silent: true });

		expect(logic.loading).toBe(false);
		expect(logic.source).toEqual(initialSource);
		expect(logic.statusCode).toBe(200);

		resolveWater({ status: 200, data: updatedSource });
		await vi.waitFor(() => {
			expect(logic.source).toEqual(updatedSource);
		});

		expect(logic.loading).toBe(false);
		expect(mockedAddUsers).toHaveBeenCalledWith(users);
		expect(mockedMapBusEmit).not.toHaveBeenCalled();
	});

	test('reload with silent: true preserves existing source and suppresses showError on non-200', async () => {
		const initialSource = makeWaterSource('water-1');
		mockedGetWater.mockResolvedValue({
			status: 500,
			error: { code: 'ServerError', description: 'Transient failure' }
		});

		const logic = new WaterLayoutState();
		logic.id = 'water-1';
		logic.response = initialSource;
		logic.statusCode = 200;

		logic.reload('water-1', { silent: true });

		await vi.waitFor(() => {
			expect(mockedGetWater).toHaveBeenCalledWith('water-1');
		});

		expect(logic.source).toEqual(initialSource);
		expect(logic.statusCode).toBe(200);
		expect(logic.error).toBeUndefined();
		expect(logic.loading).toBe(false);
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('applyUpdate sets source when none is loaded', () => {
		const updated = makeWaterSource('water-1', { status: 'broken' });
		const logic = new WaterLayoutState();

		logic.applyUpdate(updated);

		expect(logic.source).toEqual(updated);
	});

	test('applyUpdate preserves details-only fields when source is loaded', () => {
		const users = [makeUser('user-1')];
		const files = [{ id: 'file-1', small_id: 's1', large_id: 'l1' }];
		const logic = new WaterLayoutState();
		const initial = makeWaterSource('water-1', {
			status: 'active',
			files,
			users,
			comment_count: 3
		});
		logic.id = 'water-1';
		logic.response = initial;
		waterStore.add([initial]);

		const updated = makeWaterSource('water-1', { status: 'broken', lat: 40.25, lon: 44.55 });
		logic.applyUpdate(updated);

		expect(logic.source).toEqual({
			...updated,
			files,
			users,
			comment_count: 3
		});
	});

	test('applyCommentAdded increments comment_count and ignores missing source', () => {
		const logic = new WaterLayoutState();
		logic.applyCommentAdded();
		expect(logic.source).toBeUndefined();

		logic.id = 'water-1';
		const initial = makeWaterSource('water-1');
		logic.response = initial;
		waterStore.add([initial]);
		logic.applyCommentAdded();
		expect(logic.source?.comment_count).toBe(1);

		logic.applyCommentAdded();
		expect(logic.source?.comment_count).toBe(2);
	});

	test('init registers focus listener to silently reload when id is set and not loading, and cleans up', async () => {
		const updated = makeWaterSource('water-1', { status: 'broken' });
		mockedGetWater.mockResolvedValue({ status: 200, data: updated });

		const logic = new WaterLayoutState();
		const cleanup = logic.init();

		// Does nothing when id is not set
		window.dispatchEvent(new Event('focus'));
		expect(mockedGetWater).not.toHaveBeenCalled();

		// Does nothing while loading
		logic.id = 'water-1';
		logic.loading = true;
		window.dispatchEvent(new Event('focus'));
		expect(mockedGetWater).not.toHaveBeenCalled();

		// Triggers silent reload when id is set and not loading
		logic.loading = false;
		window.dispatchEvent(new Event('focus'));

		await vi.waitFor(() => {
			expect(logic.source).toEqual(updated);
		});
		expect(mockedGetWater).toHaveBeenCalledWith('water-1');
		expect(mockedMapBusEmit).not.toHaveBeenCalled();

		// Cleanup removes listener
		mockedGetWater.mockClear();
		cleanup();
		window.dispatchEvent(new Event('focus'));
		expect(mockedGetWater).not.toHaveBeenCalled();
	});
});
