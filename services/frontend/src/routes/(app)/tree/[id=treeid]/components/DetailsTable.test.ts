import type { ITree } from '$lib/types';
import { cleanup, render } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import DetailsTable from './DetailsTable.svelte';

const makeTree = (overrides: Partial<ITree> = {}): ITree => ({
	id: 'tree-1',
	lat: 40.18,
	lon: 44.51,
	address: null,
	species: 'Acer',
	notes: null,
	height: null,
	circumference: null,
	diameter: null,
	state: 'alive',
	added_at: 1700000000,
	updated_at: 1700000000,
	added_by: 'u1',
	year: null,
	replaces: null,
	replaced_by: null,
	files: [],
	...overrides
});

describe('DetailsTable', () => {
	afterEach(() => {
		cleanup();
	});

	it('renders Status row with formatted state when tree.state is set', () => {
		const { getByText } = render(DetailsTable, {
			props: { tree: makeTree({ state: 'alive' }) }
		});

		const header = getByText('Status');
		const row = header.closest('tr');
		expect(row).not.toBeNull();
		expect(row?.querySelector('td')?.textContent).toBe('alive');
	});

	it('omits Status row when tree.state is undefined', () => {
		const { queryByText } = render(DetailsTable, {
			props: { tree: makeTree({ state: undefined }) }
		});

		expect(queryByText('Status')).toBeNull();
	});

	it('renders table when only tree.state is present', () => {
		const { container, getByText } = render(DetailsTable, {
			props: {
				tree: makeTree({
					id: '',
					lat: Number.NaN,
					lon: Number.NaN,
					year: null,
					notes: null,
					state: 'dead'
				})
			}
		});

		expect(container.querySelector('.details-table')).not.toBeNull();
		const row = getByText('Status').closest('tr');
		expect(row?.querySelector('td')?.textContent).toBe('dead');
	});
});
