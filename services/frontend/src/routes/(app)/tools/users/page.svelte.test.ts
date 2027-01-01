import { getUsers } from '$lib/api/users';
import { userStore } from '$lib/stores/userStore.svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$lib/api/users', () => ({
	getUsers: vi.fn()
}));

const mockedGetUsers = vi.mocked(getUsers);

describe('users PageState', () => {
	beforeEach(() => {
		mockedGetUsers.mockReset();
		userStore.clear();
	});

	it('loads users from the API', async () => {
		mockedGetUsers.mockResolvedValue({
			status: 200,
			data: {
				users: [
					{
						id: '1',
						name: 'Alice',
						email: 'alice@example.com',
						picture: '',
						trees_count: 0,
						comments_count: 0,
						files_count: 0,
						roles: ['admin'],
						permissions: []
					}
				]
			}
		});

		const state = new PageState();
		await state.reload();

		expect(state.users).toHaveLength(1);
		expect(state.users[0].name).toBe('Alice');
		expect(state.users[0].email).toBe('alice@example.com');
		expect(state.error).toBeNull();
	});

	it('filters users by name, email, or role', async () => {
		mockedGetUsers.mockResolvedValue({
			status: 200,
			data: {
				users: [
					{
						id: '1',
						name: 'Alice',
						email: 'alice@example.com',
						picture: '',
						trees_count: 0,
						comments_count: 0,
						files_count: 0,
						roles: ['admin'],
						permissions: []
					},
					{
						id: '2',
						name: 'Bob',
						email: 'bob@example.com',
						picture: '',
						trees_count: 0,
						comments_count: 0,
						files_count: 0,
						roles: ['editor'],
						permissions: []
					}
				]
			}
		});

		const state = new PageState();
		await state.reload();

		state.query = 'bob@';
		expect(state.filteredUsers.map((user) => user.id)).toEqual(['2']);

		state.query = 'admin';
		expect(state.filteredUsers.map((user) => user.id)).toEqual(['1']);

		state.query = 'ali';
		expect(state.filteredUsers.map((user) => user.id)).toEqual(['1']);

		state.query = '  ';
		expect(state.filteredUsers).toHaveLength(2);
	});
});
