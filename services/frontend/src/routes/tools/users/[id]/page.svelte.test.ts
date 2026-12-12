import { getUserFull } from '$lib/api/users';
import { userStore } from '$lib/stores/userStore.svelte';
import { cleanup, render } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Page from './+page.svelte';

vi.mock('$app/state', () => ({
	page: {
		params: { id: '42' }
	}
}));

vi.mock('$lib/api/users', () => ({
	getUserFull: vi.fn()
}));

const mockedGetUserFull = vi.mocked(getUserFull);

describe('admin user detail page', () => {
	beforeEach(() => {
		userStore.clear();
		mockedGetUserFull.mockReset();
	});

	afterEach(() => {
		cleanup();
	});

	it('requests the user once on mount', async () => {
		mockedGetUserFull.mockImplementation(() => new Promise(() => {}));

		render(Page);
		await tick();
		await Promise.resolve();

		expect(mockedGetUserFull).toHaveBeenCalledTimes(1);
		expect(mockedGetUserFull).toHaveBeenCalledWith('42');
	});
});
