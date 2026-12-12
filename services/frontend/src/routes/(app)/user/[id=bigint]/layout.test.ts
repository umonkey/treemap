import { getUser } from '$lib/api/users';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IResponse, IUserRead } from '$lib/types';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import { UserLayoutState } from './layout.svelte.ts';

vi.mock('$lib/api/users', () => ({
	getUser: vi.fn()
}));

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

vi.mock('$lib/routes', () => ({
	goto: vi.fn(),
	routes: {
		home: () => '/'
	}
}));

const mockedGetUser = vi.mocked(getUser);
const mockedShowError = vi.mocked(showError);
const mockedGoto = vi.mocked(goto);

const makeUser = (id: string, name = `User ${id}`): IUserRead => ({
	id,
	name,
	picture: '',
	trees_count: 3,
	comments_count: 1,
	files_count: 2
});

describe('UserLayoutState', () => {
	beforeEach(() => {
		mockedGetUser.mockReset();
		mockedShowError.mockClear();
		mockedGoto.mockClear();
		userStore.clear();
	});

	test('handleClose does nothing when id is unset', async () => {
		const state = new UserLayoutState();

		await state.handleClose();

		expect(mockedGoto).not.toHaveBeenCalled();
	});

	test('handleClose closes panel to home when id is set', async () => {
		const state = new UserLayoutState();
		state.id = '42';

		await state.handleClose();

		expect(mockedGoto).toHaveBeenCalledOnce();
		expect(mockedGoto).toHaveBeenCalledWith(routes.home());
	});

	test('reload clears previous state immediately and loads user on 200', async () => {
		const updated = makeUser('2', 'Updated User');
		let resolveRequest!: (value: IResponse<IUserRead>) => void;
		mockedGetUser.mockReturnValueOnce(
			new Promise<IResponse<IUserRead>>((resolve) => {
				resolveRequest = resolve;
			})
		);

		const state = new UserLayoutState();
		state.response = makeUser('1', 'Old User');
		state.statusCode = 200;
		state.error = { code: 'OldError', description: 'Old error' };

		state.reload('2');

		expect(state.loading).toBe(true);
		expect(state.statusCode).toBeUndefined();
		expect(state.error).toBeUndefined();

		resolveRequest({ status: 200, data: updated });

		await vi.waitFor(() => {
			expect(state.loading).toBe(false);
		});

		expect(state.statusCode).toBe(200);
		expect(state.user).toEqual(updated);
		expect(state.error).toBeUndefined();
		expect(userStore.get('2')).toEqual(updated);
	});

	test('reload handles 404 without calling showError', async () => {
		const error = { code: 'UserNotFound', description: 'User not found' };
		mockedGetUser.mockResolvedValue({ status: 404, error });

		const state = new UserLayoutState();
		state.response = makeUser('1');

		state.reload('999');

		await vi.waitFor(() => {
			expect(state.loading).toBe(false);
		});

		expect(state.statusCode).toBe(404);
		expect(state.error).toEqual(error);
		expect(state.user).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('reload handles non-404 errors and calls showError', async () => {
		const error = { code: 'ServerError', description: 'Internal server error' };
		mockedGetUser.mockResolvedValue({ status: 500, error });

		const state = new UserLayoutState();
		state.reload('42');

		await vi.waitFor(() => {
			expect(state.loading).toBe(false);
		});

		expect(state.statusCode).toBe(500);
		expect(state.error).toEqual(error);
		expect(state.user).toBeUndefined();
		expect(mockedShowError).toHaveBeenCalledOnce();
		expect(mockedShowError).toHaveBeenCalledWith('Internal server error');
	});

	test('reload ignores stale response when id changes', async () => {
		let resolveFirst!: (value: IResponse<IUserRead>) => void;
		const firstPromise = new Promise<IResponse<IUserRead>>((resolve) => {
			resolveFirst = resolve;
		});
		const secondUser = makeUser('2');

		mockedGetUser.mockReturnValueOnce(firstPromise);
		mockedGetUser.mockResolvedValueOnce({ status: 200, data: secondUser });

		const state = new UserLayoutState();
		state.reload('1');
		state.reload('2');

		await vi.waitFor(() => {
			expect(state.user).toEqual(secondUser);
		});

		resolveFirst({
			status: 500,
			error: { code: 'ServerError', description: 'Stale error' }
		});
		await Promise.resolve();

		expect(state.user).toEqual(secondUser);
		expect(state.statusCode).toBe(200);
		expect(state.error).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('silent reload preserves loading and updates data on 200', async () => {
		const initial = makeUser('42', 'Initial');
		const refreshed = makeUser('42', 'Refreshed');
		let resolveRequest!: (value: IResponse<IUserRead>) => void;
		mockedGetUser.mockReturnValueOnce(
			new Promise<IResponse<IUserRead>>((resolve) => {
				resolveRequest = resolve;
			})
		);

		const state = new UserLayoutState();
		state.id = '42';
		state.response = initial;
		state.statusCode = 200;

		state.reload('42', { silent: true });

		expect(state.loading).toBe(false);
		expect(state.user).toEqual(initial);
		expect(state.statusCode).toBe(200);

		resolveRequest({ status: 200, data: refreshed });

		await vi.waitFor(() => {
			expect(state.user).toEqual(refreshed);
		});

		expect(state.loading).toBe(false);
		expect(state.statusCode).toBe(200);
		expect(state.error).toBeUndefined();
		expect(userStore.get('42')).toEqual(refreshed);
	});

	test('silent reload preserves existing data and suppresses showError on failure', async () => {
		const existing = makeUser('42', 'Existing');
		mockedGetUser.mockResolvedValue({
			status: 500,
			error: { code: 'ServerError', description: 'Transient error' }
		});

		const state = new UserLayoutState();
		state.id = '42';
		state.response = existing;
		state.statusCode = 200;

		state.reload('42', { silent: true });

		await vi.waitFor(() => {
			expect(mockedGetUser).toHaveBeenCalledWith('42');
		});

		expect(state.user).toEqual(existing);
		expect(state.statusCode).toBe(200);
		expect(state.error).toBeUndefined();
		expect(state.loading).toBe(false);
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('init registers focus listener for silent reload and cleans up', async () => {
		const refreshed = makeUser('42', 'Focused');
		mockedGetUser.mockResolvedValue({ status: 200, data: refreshed });

		const state = new UserLayoutState();
		const cleanup = state.init();

		// No id yet -> focus does nothing.
		window.dispatchEvent(new Event('focus'));
		expect(mockedGetUser).not.toHaveBeenCalled();

		// Currently loading -> focus does nothing.
		state.id = '42';
		state.loading = true;
		window.dispatchEvent(new Event('focus'));
		expect(mockedGetUser).not.toHaveBeenCalled();

		// Active id and not loading -> focus triggers silent reload.
		state.loading = false;
		window.dispatchEvent(new Event('focus'));

		await vi.waitFor(() => {
			expect(state.user).toEqual(refreshed);
		});
		expect(mockedGetUser).toHaveBeenCalledTimes(1);
		expect(state.loading).toBe(false);

		// Cleanup unregisters listeners.
		cleanup();
		window.dispatchEvent(new Event('focus'));
		document.dispatchEvent(new Event('visibilitychange'));
		expect(mockedGetUser).toHaveBeenCalledTimes(1);
	});
});
