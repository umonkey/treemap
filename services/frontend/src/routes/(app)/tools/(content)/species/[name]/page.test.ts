import { getSpecies } from '$lib/api/species';
import { cleanup, render } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Page from './+page.svelte';

vi.mock('$app/state', () => ({
	page: {
		params: { name: 'Quercus' }
	}
}));

vi.mock('$lib/api/species', () => ({
	getSpecies: vi.fn()
}));

const mockedGetSpecies = vi.mocked(getSpecies);

describe('species detail page', () => {
	beforeEach(() => {
		mockedGetSpecies.mockReset();
	});

	afterEach(() => {
		cleanup();
	});

	it('requests the species once on mount', async () => {
		mockedGetSpecies.mockImplementation(() => new Promise(() => {}));

		render(Page);
		await tick();
		await Promise.resolve();

		expect(mockedGetSpecies).toHaveBeenCalledTimes(1);
		expect(mockedGetSpecies).toHaveBeenCalledWith('Quercus');
	});
});
