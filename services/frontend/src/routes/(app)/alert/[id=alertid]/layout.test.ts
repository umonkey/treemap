import { goto } from '$app/navigation';
import { getAlert, type IAlert } from '$lib/api/alerts';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { routes } from '$lib/routes';
import { addAlerts, alertStore } from '$lib/stores/alertStore.svelte';
import type { IResponse } from '$lib/types';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import { AlertLayoutState } from './layout.svelte.ts';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

vi.mock('$lib/api/alerts', () => ({
	getAlert: vi.fn()
}));

vi.mock('$lib/buses/mapBus', () => ({
	mapBus: {
		emit: vi.fn()
	}
}));

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

const mockedGoto = vi.mocked(goto);
const mockedGetAlert = vi.mocked(getAlert);
const mockedMapBusEmit = vi.mocked(mapBus.emit);
const mockedShowError = vi.mocked(showError);

const makeAlert = (id: string, overrides: Partial<IAlert> = {}): IAlert => ({
	id,
	lat: 40.18,
	lon: 44.51,
	created_at: 100,
	description: 'Fallen branch',
	source: 'web',
	editable: true,
	photo_count: 1,
	comment_count: 0,
	...overrides
});

describe('AlertLayoutState', () => {
	beforeEach(() => {
		alertStore.clear();
		mockedGoto.mockClear();
		mockedGetAlert.mockReset();
		mockedMapBusEmit.mockClear();
		mockedShowError.mockClear();
	});

	test('handleClose does nothing when id is undefined', async () => {
		const logic = new AlertLayoutState();

		await logic.handleClose(routes.alertDetails('42'));

		expect(mockedMapBusEmit).not.toHaveBeenCalled();
		expect(mockedGoto).not.toHaveBeenCalled();
	});

	test('handleClose clears pin and navigates to map on details and tab routes', async () => {
		for (const pathname of [routes.alertDetails('42'), routes.alertHistory('42'), undefined]) {
			mockedMapBusEmit.mockClear();
			mockedGoto.mockClear();

			const logic = new AlertLayoutState();
			logic.id = '42';

			await logic.handleClose(pathname);

			expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
			expect(mockedGoto).toHaveBeenCalledOnce();
			expect(mockedGoto).toHaveBeenCalledWith(routes.map());
		}
	});

	test('handleClose navigates to alert details without clearing pin when on alertEdit', async () => {
		const logic = new AlertLayoutState();
		logic.id = '42';

		await logic.handleClose(routes.alertEdit('42'));

		expect(mockedMapBusEmit).not.toHaveBeenCalled();
		expect(mockedGoto).toHaveBeenCalledOnce();
		expect(mockedGoto).toHaveBeenCalledWith(routes.alertDetails('42'));
	});

	test('reload clears previous state immediately and loads alert on 200', async () => {
		const alert = makeAlert('alert-1', { lat: 40.2, lon: 44.6 });
		let resolveAlert!: (value: IResponse<IAlert>) => void;
		mockedGetAlert.mockReturnValue(
			new Promise((resolve) => {
				resolveAlert = resolve;
			})
		);

		const logic = new AlertLayoutState();
		logic.id = 'old-alert';
		logic.response = makeAlert('old-alert');
		logic.statusCode = 500;
		logic.error = { code: 'OldError', description: 'Old error' };

		logic.reload('alert-1');

		expect(logic.alert).toBeUndefined();
		expect(logic.statusCode).toBeUndefined();
		expect(logic.error).toBeUndefined();
		expect(logic.loading).toBe(true);
		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);

		resolveAlert({ status: 200, data: alert });
		await vi.waitFor(() => {
			expect(logic.loading).toBe(false);
		});

		expect(logic.statusCode).toBe(200);
		expect(logic.alert).toEqual(alert);
		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', { lat: 40.2, lng: 44.6 });
		expect(mockedMapBusEmit).toHaveBeenCalledWith('move', { lat: 40.2, lng: 44.6 });
	});

	test('reload handles 404 without calling showError', async () => {
		const error = { code: 'AlertNotFound', description: 'Alert not found' };
		mockedGetAlert.mockResolvedValue({ status: 404, error });

		const logic = new AlertLayoutState();
		logic.id = 'old-alert';
		logic.response = makeAlert('old-alert');

		logic.reload('missing-alert');

		await vi.waitFor(() => {
			expect(logic.loading).toBe(false);
		});

		expect(logic.statusCode).toBe(404);
		expect(logic.error).toEqual(error);
		expect(logic.alert).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('reload handles non-404 errors and calls showError', async () => {
		const error = { code: 'ServerError', description: 'Internal server error' };
		mockedGetAlert.mockResolvedValue({ status: 500, error });

		const logic = new AlertLayoutState();
		logic.reload('alert-1');

		await vi.waitFor(() => {
			expect(logic.loading).toBe(false);
		});

		expect(logic.statusCode).toBe(500);
		expect(logic.error).toEqual(error);
		expect(logic.alert).toBeUndefined();
		expect(mockedShowError).toHaveBeenCalledOnce();
		expect(mockedShowError).toHaveBeenCalledWith('Internal server error');
	});

	test('reload ignores stale response when id changes', async () => {
		let resolveFirst!: (value: IResponse<IAlert>) => void;
		const firstPromise = new Promise<IResponse<IAlert>>((resolve) => {
			resolveFirst = resolve;
		});
		const secondAlert = makeAlert('alert-2');

		mockedGetAlert.mockReturnValueOnce(firstPromise);
		mockedGetAlert.mockResolvedValueOnce({ status: 200, data: secondAlert });

		const logic = new AlertLayoutState();
		logic.reload('alert-1');
		logic.reload('alert-2');

		await vi.waitFor(() => {
			expect(logic.alert).toEqual(secondAlert);
		});

		resolveFirst({
			status: 500,
			error: { code: 'ServerError', description: 'Stale error' }
		});
		await Promise.resolve();

		expect(logic.alert).toEqual(secondAlert);
		expect(logic.statusCode).toBe(200);
		expect(logic.error).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('reload with silent: true updates alert on 200 without clearing state, setting loading, or moving map', async () => {
		const initialAlert = makeAlert('alert-1', { description: 'Initial' });
		const updatedAlert = makeAlert('alert-1', { description: 'Updated' });
		let resolveAlert!: (value: IResponse<IAlert>) => void;
		mockedGetAlert.mockReturnValue(
			new Promise((resolve) => {
				resolveAlert = resolve;
			})
		);

		const logic = new AlertLayoutState();
		logic.id = 'alert-1';
		logic.response = initialAlert;
		logic.statusCode = 200;

		logic.reload('alert-1', { silent: true });

		expect(logic.loading).toBe(false);
		expect(logic.alert).toEqual(initialAlert);
		expect(logic.statusCode).toBe(200);

		resolveAlert({ status: 200, data: updatedAlert });
		await vi.waitFor(() => {
			expect(logic.alert).toEqual(updatedAlert);
		});

		expect(logic.loading).toBe(false);
		expect(mockedMapBusEmit).not.toHaveBeenCalled();
	});

	test('applyUpdate updates alert', () => {
		const updated = makeAlert('alert-1', { description: 'Edited' });
		const logic = new AlertLayoutState();

		logic.applyUpdate(updated);

		expect(logic.alert).toEqual(updated);
	});

	test('applyCommentAdded increments comment_count and ignores missing alert', () => {
		const logic = new AlertLayoutState();
		logic.applyCommentAdded();
		expect(logic.alert).toBeUndefined();

		logic.id = 'alert-1';
		const initial = makeAlert('alert-1', { comment_count: 0 });
		logic.response = initial;
		addAlerts([initial]);
		logic.applyCommentAdded();
		expect(logic.alert?.comment_count).toBe(1);

		logic.applyCommentAdded();
		expect(logic.alert?.comment_count).toBe(2);
	});

	test('init registers focus listener and clears pin on cleanup', async () => {
		const updated = makeAlert('alert-1', { description: 'Focused' });
		mockedGetAlert.mockResolvedValue({ status: 200, data: updated });

		const logic = new AlertLayoutState();
		const cleanup = logic.init();

		window.dispatchEvent(new Event('focus'));
		expect(mockedGetAlert).not.toHaveBeenCalled();

		logic.id = 'alert-1';
		logic.loading = true;
		window.dispatchEvent(new Event('focus'));
		expect(mockedGetAlert).not.toHaveBeenCalled();

		logic.loading = false;
		window.dispatchEvent(new Event('focus'));

		await vi.waitFor(() => {
			expect(logic.alert).toEqual(updated);
		});
		expect(mockedGetAlert).toHaveBeenCalledWith('alert-1');
		expect(mockedMapBusEmit).not.toHaveBeenCalled();

		mockedGetAlert.mockClear();
		cleanup();
		expect(mockedMapBusEmit).toHaveBeenCalledWith('pin', undefined);
		window.dispatchEvent(new Event('focus'));
		expect(mockedGetAlert).not.toHaveBeenCalled();
	});
});
