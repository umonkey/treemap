import { getUser } from '$lib/api/users';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { addUsers } from '$lib/stores/userStore';
import type { IResponse, IUserWithRights } from '$lib/types';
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
		home: () => '/',
		userDetails: (id: string) => `/user/${id}`
	}
}));

vi.mock('$lib/stores/userStore', () => ({
	addUsers: vi.fn()
}));

const mockedGetUser = vi.mocked(getUser);
const mockedShowError = vi.mocked(showError);
const mockedGoto = vi.mocked(goto);
const mockedAddUsers = vi.mocked(addUsers);

const makeUserWithRights = (id: string, name = `User ${id}`): IUserWithRights => ({
	user: {
		id,
		name,
		email: `${id}@example.com`,
		picture: '',
		trees_count: 3,
		comments_count: 1,
		files_count: 2,
		last_active_at: 1000
	},
	roles: ['User'],
	permissions: []
});

describe('UserLayoutState', () => {
	beforeEach(() => {
		mockedGetUser.mockReset();
		mockedShowError.mockClear();
		mockedGoto.mockClear();
		mockedAddUsers.mockClear();
	});

	test('handleClose does nothing when id is unset', async () => {
		const state = new UserLayoutState();

		await state.handleClose(true);

		expect(mockedGoto).not.toHaveBeenCalled();
	});

	test('handleClose navigates home from root user route', async () => {
		const state = new UserLayoutState();
		state.id = '42';

		await state.handleClose(true);

		expect(mockedGoto).toHaveBeenCalledOnce();
		expect(mockedGoto).toHaveBeenCalledWith(routes.home());
	});

	test('handleClose navigates to user details from nested route', async () => {
		const state = new UserLayoutState();
		state.id = '42';

		await state.handleClose(false);

		expect(mockedGoto).toHaveBeenCalledOnce();
		expect(mockedGoto).toHaveBeenCalledWith(routes.userDetails('42'));
	});

	test('reload clears previous state immediately and loads user on 200', async () => {
		const updated = makeUserWithRights('2', 'Updated User');
		let resolveRequest!: (value: IResponse<IUserWithRights>) => void;
		mockedGetUser.mockReturnValueOnce(
			new Promise<IResponse<IUserWithRights>>((resolve) => {
				resolveRequest = resolve;
			})
		);

		const state = new UserLayoutState();
		state.userWithRights = makeUserWithRights('1', 'Old User');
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
		expect(state.userWithRights).toEqual(updated);
		expect(state.error).toBeUndefined();
		expect(mockedAddUsers).toHaveBeenCalledOnce();
		expect(mockedAddUsers).toHaveBeenCalledWith([updated.user]);
	});

	test('reload handles 404 without calling showError', async () => {
		const error = { code: 'UserNotFound', description: 'User not found' };
		mockedGetUser.mockResolvedValue({ status: 404, error });

		const state = new UserLayoutState();
		state.userWithRights = makeUserWithRights('1');

		state.reload('999');

		await vi.waitFor(() => {
			expect(state.loading).toBe(false);
		});

		expect(state.statusCode).toBe(404);
		expect(state.error).toEqual(error);
		expect(state.userWithRights).toBeUndefined();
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
		expect(state.userWithRights).toBeUndefined();
		expect(mockedShowError).toHaveBeenCalledOnce();
		expect(mockedShowError).toHaveBeenCalledWith('Internal server error');
	});

	test('reload ignores stale response when id changes', async () => {
		let resolveFirst!: (value: IResponse<IUserWithRights>) => void;
		const firstPromise = new Promise<IResponse<IUserWithRights>>((resolve) => {
			resolveFirst = resolve;
		});
		const secondUser = makeUserWithRights('2');

		mockedGetUser.mockReturnValueOnce(firstPromise);
		mockedGetUser.mockResolvedValueOnce({ status: 200, data: secondUser });

		const state = new UserLayoutState();
		state.reload('1');
		state.reload('2');

		await vi.waitFor(() => {
			expect(state.userWithRights).toEqual(secondUser);
		});

		resolveFirst({
			status: 500,
			error: { code: 'ServerError', description: 'Stale error' }
		});
		await Promise.resolve();

		expect(state.userWithRights).toEqual(secondUser);
		expect(state.statusCode).toBe(200);
		expect(state.error).toBeUndefined();
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('silent reload preserves loading and updates data on 200', async () => {
		const initial = makeUserWithRights('42', 'Initial');
		const refreshed = makeUserWithRights('42', 'Refreshed');
		let resolveRequest!: (value: IResponse<IUserWithRights>) => void;
		mockedGetUser.mockReturnValueOnce(
			new Promise<IResponse<IUserWithRights>>((resolve) => {
				resolveRequest = resolve;
			})
		);

		const state = new UserLayoutState();
		state.id = '42';
		state.userWithRights = initial;
		state.statusCode = 200;

		state.reload('42', { silent: true });

		expect(state.loading).toBe(false);
		expect(state.userWithRights).toEqual(initial);
		expect(state.statusCode).toBe(200);

		resolveRequest({ status: 200, data: refreshed });

		await vi.waitFor(() => {
			expect(state.userWithRights).toEqual(refreshed);
		});

		expect(state.loading).toBe(false);
		expect(state.statusCode).toBe(200);
		expect(state.error).toBeUndefined();
		expect(mockedAddUsers).toHaveBeenCalledWith([refreshed.user]);
	});

	test('silent reload preserves existing data and suppresses showError on failure', async () => {
		const existing = makeUserWithRights('42', 'Existing');
		mockedGetUser.mockResolvedValue({
			status: 500,
			error: { code: 'ServerError', description: 'Transient error' }
		});

		const state = new UserLayoutState();
		state.id = '42';
		state.userWithRights = existing;
		state.statusCode = 200;

		state.reload('42', { silent: true });

		await vi.waitFor(() => {
			expect(mockedGetUser).toHaveBeenCalledWith('42');
		});

		expect(state.userWithRights).toEqual(existing);
		expect(state.statusCode).toBe(200);
		expect(state.error).toBeUndefined();
		expect(state.loading).toBe(false);
		expect(mockedShowError).not.toHaveBeenCalled();
	});

	test('init registers focus listener for silent reload and cleans up', async () => {
		const refreshed = makeUserWithRights('42', 'Focused');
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
			expect(state.userWithRights).toEqual(refreshed);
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
