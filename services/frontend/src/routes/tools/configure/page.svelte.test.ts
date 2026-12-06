import { getInstance, updateInstance } from '$lib/api/instance';
import { showError } from '$lib/errors';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$lib/api/instance', () => ({
	getInstance: vi.fn(),
	updateInstance: vi.fn()
}));

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

vi.mock('$lib/stores/settings.svelte', () => ({
	settingsState: {
		load: vi.fn()
	}
}));

const mockedGetInstance = vi.mocked(getInstance);
const mockedUpdateInstance = vi.mocked(updateInstance);
const mockedShowError = vi.mocked(showError);

describe('configure PageState', () => {
	beforeEach(() => {
		mockedGetInstance.mockReset();
		mockedUpdateInstance.mockReset();
		mockedShowError.mockReset();
	});

	it('loads the instance settings from the API', async () => {
		mockedGetInstance.mockResolvedValue({
			status: 200,
			data: {
				name: 'Example Trees',
				description: 'A test instance.',
				is_private: true
			}
		});

		const state = new PageState();

		await state.reload();

		expect(state.name).toBe('Example Trees');
		expect(state.description).toBe('A test instance.');
		expect(state.isPrivate).toBe(true);
	});

	it('falls back to an empty description when the API returns null', async () => {
		mockedGetInstance.mockResolvedValue({
			status: 200,
			data: {
				name: 'Example Trees',
				description: null,
				is_private: false
			}
		});

		const state = new PageState();

		await state.reload();

		expect(state.description).toBe('');
		expect(state.isPrivate).toBe(false);
	});

	it('sends the instance settings on apply', async () => {
		mockedUpdateInstance.mockResolvedValue({ status: 204 });

		const state = new PageState();
		state.name = 'Example Trees';
		state.description = 'A test instance.';
		state.isPrivate = true;

		await state.apply();

		expect(mockedUpdateInstance).toHaveBeenCalledWith({
			name: 'Example Trees',
			description: 'A test instance.',
			is_private: true
		});
	});

	it('shows an error message when saving fails', async () => {
		mockedUpdateInstance.mockResolvedValue({
			status: 400,
			error: { code: 'BadRequest', description: 'Invalid name.' }
		});

		const state = new PageState();

		await state.apply();

		expect(mockedShowError).toHaveBeenCalledWith('Invalid name.');
	});
});
