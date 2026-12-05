import { addUsers } from '$lib/stores/userStore';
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

	it('renders Added by row linking to user profile when added_by is present', () => {
		addUsers([
			{
				id: 'u1',
				name: 'Alice',
				email: 'alice@example.com',
				picture: '',
				trees_count: 1,
				comments_count: 0,
				updates_count: 0,
				files_count: 0,
				last_active_at: 0
			}
		]);

		const { getByText } = render(DetailsTable, {
			props: { tree: makeTree({ added_by: 'u1' }) }
		});

		const row = getByText('Added by').closest('tr');
		const link = row?.querySelector('td a');
		expect(link).not.toBeNull();
		expect(link?.textContent?.trim()).toBe('Alice');
		expect(link?.getAttribute('href')).toBe('/user/u1');
	});

	it('omits Added by row when added_by is empty', () => {
		const { queryByText } = render(DetailsTable, {
			props: { tree: makeTree({ added_by: '' }) }
		});

		expect(queryByText('Added by')).toBeNull();
	});

	it('renders Replaces tree row linking to replaced tree when replaces is set', () => {
		const { getByText } = render(DetailsTable, {
			props: { tree: makeTree({ replaces: '12345' }) }
		});

		const row = getByText('Replaces tree').closest('tr');
		const link = row?.querySelector('td a');
		expect(link).not.toBeNull();
		expect(link?.textContent?.trim()).toBe('12345');
		expect(link?.getAttribute('href')).toBe('/tree/12345');
	});

	it('omits Replaces tree row when replaces is null', () => {
		const { queryByText } = render(DetailsTable, {
			props: { tree: makeTree({ replaces: null }) }
		});

		expect(queryByText('Replaces tree')).toBeNull();
	});

	it('renders Replaced by tree row linking to replacement tree when replaced_by is set', () => {
		const { getByText } = render(DetailsTable, {
			props: { tree: makeTree({ replaced_by: '67890' }) }
		});

		const row = getByText('Replaced by tree').closest('tr');
		const link = row?.querySelector('td a');
		expect(link).not.toBeNull();
		expect(link?.textContent?.trim()).toBe('67890');
		expect(link?.getAttribute('href')).toBe('/tree/67890');
	});

	it('omits Replaced by tree row when replaced_by is null', () => {
		const { queryByText } = render(DetailsTable, {
			props: { tree: makeTree({ replaced_by: null }) }
		});

		expect(queryByText('Replaced by tree')).toBeNull();
	});
});
