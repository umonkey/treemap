import { createUser, getUsers } from '$lib/api/users';
import { showError } from '$lib/errors';
import { userStore } from '$lib/stores/userStore.svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$lib/api/users', () => ({
	getUsers: vi.fn(),
	createUser: vi.fn()
}));

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

const mockedGetUsers = vi.mocked(getUsers);
const mockedCreateUser = vi.mocked(createUser);
const mockedShowError = vi.mocked(showError);

describe('users PageState', () => {
	beforeEach(() => {
		mockedGetUsers.mockReset();
		mockedCreateUser.mockReset();
		mockedShowError.mockReset();
		userStore.clear();
	});

	it('loads users from the API', async () => {
		mockedGetUsers.mockResolvedValue({
			status: 200,
			data: {
				users: [
					{
						user: {
							id: '1',
							name: 'Alice',
							email: 'alice@example.com',
							picture: '',
							trees_count: 0,
							comments_count: 0,
							files_count: 0,
							last_active_at: 0
						},
						roles: ['admin'],
						permissions: []
					}
				]
			}
		});

		const state = new PageState();
		await state.reload();

		expect(state.users).toHaveLength(1);
		expect(state.users[0].user.name).toBe('Alice');
		expect(state.error).toBeNull();
	});

	it('creates a user, resets the form, and reloads the list', async () => {
		mockedCreateUser.mockResolvedValue({ status: 201 });
		mockedGetUsers.mockResolvedValue({
			status: 200,
			data: { users: [] }
		});

		const state = new PageState();
		state.inviteEmail = ' bob@example.com ';
		state.inviteName = ' Bob ';
		state.inviteRole = 'editor';

		await state.invite();

		expect(mockedCreateUser).toHaveBeenCalledWith({
			email: 'bob@example.com',
			name: 'Bob',
			role: 'editor'
		});
		expect(state.inviteEmail).toBe('');
		expect(state.inviteName).toBe('');
		expect(state.inviteRole).toBe('user');
		expect(mockedGetUsers).toHaveBeenCalledTimes(1);
	});

	it('shows an error when email is empty', async () => {
		const state = new PageState();
		state.inviteEmail = '   ';

		await state.invite();

		expect(mockedCreateUser).not.toHaveBeenCalled();
		expect(mockedShowError).toHaveBeenCalled();
	});

	it('shows an error when createUser fails', async () => {
		mockedCreateUser.mockResolvedValue({
			status: 400,
			error: { code: 'BadRequest', description: 'User already exists.' }
		});

		const state = new PageState();
		state.inviteEmail = 'alice@example.com';

		await state.invite();

		expect(mockedShowError).toHaveBeenCalledWith('User already exists.');
		expect(mockedGetUsers).not.toHaveBeenCalled();
	});
});
