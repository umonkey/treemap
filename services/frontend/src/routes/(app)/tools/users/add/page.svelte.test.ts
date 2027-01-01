import { goto } from '$app/navigation';
import { createUser } from '$lib/api/users';
import { showError } from '$lib/errors';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

vi.mock('$lib/api/users', () => ({
	createUser: vi.fn()
}));

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

const mockedGoto = vi.mocked(goto);
const mockedCreateUser = vi.mocked(createUser);
const mockedShowError = vi.mocked(showError);

describe('add user PageState', () => {
	beforeEach(() => {
		mockedGoto.mockReset();
		mockedCreateUser.mockReset();
		mockedShowError.mockReset();
	});

	it('creates a user and returns to the list', async () => {
		mockedCreateUser.mockResolvedValue({ status: 201 });

		const state = new PageState();
		state.email = ' bob@example.com ';
		state.name = ' Bob ';
		state.role = 'editor';

		await state.invite();

		expect(mockedCreateUser).toHaveBeenCalledWith({
			email: 'bob@example.com',
			name: 'Bob',
			role: 'editor'
		});
		expect(mockedGoto).toHaveBeenCalledWith('/tools/users');
	});

	it('shows an error when email is empty', async () => {
		const state = new PageState();
		state.email = '   ';

		await state.invite();

		expect(mockedCreateUser).not.toHaveBeenCalled();
		expect(mockedShowError).toHaveBeenCalled();
		expect(mockedGoto).not.toHaveBeenCalled();
	});

	it('shows an error when createUser fails', async () => {
		mockedCreateUser.mockResolvedValue({
			status: 400,
			error: { code: 'BadRequest', description: 'User already exists.' }
		});

		const state = new PageState();
		state.email = 'alice@example.com';

		await state.invite();

		expect(mockedShowError).toHaveBeenCalledWith('User already exists.');
		expect(mockedGoto).not.toHaveBeenCalled();
	});
});
