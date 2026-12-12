import { authStore } from '$lib/stores/authStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { ILoginResponse } from '$lib/types';
import { cleanup, render } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Page from './+page.svelte';

const auth: ILoginResponse = {
	token: 'secret',
	user: {
		id: 'user1',
		name: 'John Doe',
		picture: '',
		email: 'john@example.com',
		trees_count: 0,
		comments_count: 0,
		files_count: 0,
		last_active_at: 0
	},
	roles: ['admin'],
	permissions: ['user:manage']
};

const flush = async (): Promise<void> => {
	await tick();
	await Promise.resolve();
};

describe('users page', () => {
	let fetchMock: ReturnType<typeof vi.fn>;

	beforeEach(() => {
		userStore.clear();
		authStore.set(auth);

		fetchMock = vi.fn(async (req: Request) => {
			if (req.url.includes('api/admin/users')) {
				return {
					ok: true,
					status: 200,
					json: async () => ({ users: [] })
				} as unknown as Response;
			}

			console.warn(`[test] Failing an unexpected fetch call: ${req.url}`);

			throw new Error(`Unexpected fetch call: ${req.url}`);
		});

		vi.stubGlobal('fetch', fetchMock);
	});

	afterEach(() => {
		authStore.set(undefined);
		userStore.clear();
		cleanup();
	});

	it('requests the admin user list once when the stored token is refreshed after mount', async () => {
		render(Page);
		await flush();

		// Mimic validateStoredToken(): verifyToken writes a fresh object with the same token.
		authStore.set({ ...auth, user: { ...auth.user } });
		await flush();

		const userCalls = fetchMock.mock.calls.filter(([req]) =>
			(req as Request).url.includes('api/admin/users')
		);

		expect(userCalls).toHaveLength(1);
		expect((userCalls[0][0] as Request).headers.get('Authorization')).toBe('Bearer secret');
	});
});
