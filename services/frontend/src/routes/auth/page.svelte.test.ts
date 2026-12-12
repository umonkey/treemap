import { goto } from '$app/navigation';
import { verifyToken } from '$lib/api/users';
import { routes } from '$lib/routes';
import { authStore } from '$lib/stores/authStore.svelte';
import type { IUser, IUserRead } from '$lib/types';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

vi.mock('$lib/api/users', () => ({
	verifyToken: vi.fn()
}));

const mockedGoto = vi.mocked(goto);
const mockedVerifyToken = vi.mocked(verifyToken);

const testUser: IUser = {
	id: '42',
	name: 'Alice',
	email: 'alice@example.com',
	picture: '',
	trees_count: 0,
	comments_count: 0,
	files_count: 0
};

const testUserRead: IUserRead = {
	id: '42',
	name: 'Alice',
	picture: '',
	trees_count: 0,
	comments_count: 0,
	files_count: 0
};

describe('auth callback PageState', () => {
	beforeEach(() => {
		mockedGoto.mockReset();
		mockedVerifyToken.mockReset();
		authStore.set(undefined);
	});

	it('sets error and stops loading when token or state is missing', async () => {
		const pageState = new PageState();

		await pageState.init(null, '/profile');

		expect(pageState.error).toBe(true);
		expect(pageState.loading).toBe(false);
		expect(pageState.redirect).toBeNull();
		expect(mockedVerifyToken).not.toHaveBeenCalled();

		const missingState = new PageState();
		await missingState.init('tok', null);

		expect(missingState.error).toBe(true);
		expect(missingState.loading).toBe(false);
		expect(missingState.redirect).toBeNull();
		expect(mockedVerifyToken).not.toHaveBeenCalled();
	});

	it('stores auth state and sets redirect when token verification succeeds', async () => {
		mockedVerifyToken.mockResolvedValueOnce({
			status: 200,
			data: {
				user: testUserRead,
				email: 'alice@example.com',
				roles: ['User'],
				permissions: ['tree:write']
			}
		});

		const pageState = new PageState();
		await pageState.init('valid-token', '/profile');

		expect(mockedVerifyToken).toHaveBeenCalledWith('valid-token');
		expect(pageState.error).toBe(false);
		expect(pageState.loading).toBe(false);
		expect(pageState.redirect).toBe('/profile');
		expect(authStore.value).toEqual({
			token: 'valid-token',
			user: testUser,
			roles: ['User'],
			permissions: ['tree:write']
		});
	});

	it('sets error when token verification returns non-200', async () => {
		mockedVerifyToken.mockResolvedValueOnce({
			status: 401,
			error: { code: 'Unauthorized', description: 'Invalid token.' }
		});

		const pageState = new PageState();
		await pageState.init('bad-token', '/profile');

		expect(pageState.error).toBe(true);
		expect(pageState.loading).toBe(false);
		expect(pageState.redirect).toBeNull();
		expect(authStore.value).toBeUndefined();
	});

	it('sets error when token verification throws', async () => {
		const errorSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
		mockedVerifyToken.mockRejectedValueOnce(new Error('Network error'));

		const pageState = new PageState();
		await pageState.init('bad-token', '/profile');

		expect(pageState.error).toBe(true);
		expect(pageState.loading).toBe(false);
		expect(pageState.redirect).toBeNull();
		errorSpy.mockRestore();
	});

	it('navigates home when continuing anonymously', () => {
		const pageState = new PageState();

		pageState.handleContinueAnonymously();

		expect(mockedGoto).toHaveBeenCalledWith(routes.home());
	});
});
