import { addUsers } from '$lib/stores/userStore';
import type { IChange } from '$lib/types';
import { cleanup, render } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import ChangeList from './ChangeList.svelte';

describe('ChangeList', () => {
	afterEach(() => {
		cleanup();
	});

	it('renders grouped commit-log timeline with markers, connecting lines, and attribution', () => {
		addUsers([
			{
				id: 'u1',
				name: 'John Doe',
				email: 'john@example.com',
				picture: 'https://example.com/john.jpg',
				trees_count: 1,
				comments_count: 0,
				updates_count: 1,
				files_count: 0,
				last_active_at: 0
			}
		]);

		const changes: IChange[] = [
			{
				id: 'c1',
				tree_id: 'tree-1',
				name: 'state',
				value: 'alive',
				added_at: Date.UTC(2024, 5, 1, 10, 0, 0) / 1000,
				added_by: 'u1'
			},
			{
				id: 'c2',
				tree_id: 'tree-1',
				name: 'notes',
				value: '',
				added_at: Date.UTC(2024, 5, 1, 11, 0, 0) / 1000,
				added_by: 'u1'
			},
			{
				id: 'c3',
				tree_id: 'tree-1',
				name: 'species',
				value: 'Acer',
				added_at: Date.UTC(2024, 5, 2, 12, 0, 0) / 1000,
				added_by: 'missing-user'
			}
		];

		const { container } = render(ChangeList, {
			props: { changes }
		});

		const items = container.querySelectorAll('.commit-item');
		expect(items).toHaveLength(2);

		// Circle marker on each item, vertical line only between items (not after the last item)
		expect(container.querySelectorAll('.marker')).toHaveLength(2);
		expect(container.querySelectorAll('.timeline .line')).toHaveLength(1);
		expect(items[0]?.querySelector('.timeline .line')).not.toBeNull();
		expect(items[1]?.querySelector('.timeline .line')).toBeNull();

		// Newest group first
		expect(items[0]?.textContent?.replace(/\s+/g, ' ').trim()).toContain('Identified as Acer');
		expect(items[0]?.querySelector('em')?.textContent).toBe('Acer');
		expect(items[0]?.querySelector('.attribution')?.textContent?.trim()).toBe(
			'(unknown user) · 2024-06-02'
		);

		// Merged group for u1 on 2024-06-01
		expect(items[1]?.textContent).toContain('Set "state" to "alive"');
		expect(items[1]?.textContent).toContain('Removed "notes"');
		expect(items[1]?.querySelector('.attribution')?.textContent?.trim()).toBe(
			'John Doe · 2024-06-01'
		);
	});

	it('renders empty state when there are no changes', () => {
		const { container } = render(ChangeList, {
			props: { changes: [] }
		});

		expect(container.querySelectorAll('.commit-item')).toHaveLength(0);
		expect(container.textContent).toContain('No changes found for this tree.');
	});

	it('renders osm_id changes as a link to OpenStreetMap', () => {
		const changes: IChange[] = [
			{
				id: 'c1',
				tree_id: 'tree-1',
				name: 'osm_id',
				value: '13893913103',
				added_at: Date.UTC(2024, 5, 1, 10, 0, 0) / 1000,
				added_by: 'missing-user'
			}
		];

		const { container } = render(ChangeList, {
			props: { changes }
		});

		const line = container.querySelector('.line-text');
		expect(line?.textContent?.replace(/\s+/g, ' ').trim()).toBe('Linked to OSM node 13893913103');

		const link = line?.querySelector('a');
		expect(link).not.toBeNull();
		expect(link?.getAttribute('href')).toBe('https://www.openstreetmap.org/node/13893913103');
		expect(link?.getAttribute('target')).toBe('_blank');
		expect(link?.getAttribute('rel')).toBe('noopener noreferrer');
		expect(link?.textContent).toBe('13893913103');
	});

	it('renders replaced_by changes as an internal link to the replacement tree', () => {
		const changes: IChange[] = [
			{
				id: 'c1',
				tree_id: 'tree-1',
				name: 'replaced_by',
				value: '12345',
				added_at: Date.UTC(2024, 5, 1, 10, 0, 0) / 1000,
				added_by: 'missing-user'
			}
		];

		const { container } = render(ChangeList, {
			props: { changes }
		});

		const line = container.querySelector('.line-text');
		expect(line?.textContent?.replace(/\s+/g, ' ').trim()).toBe('Replaced this with another tree');

		const link = line?.querySelector('a');
		expect(link).not.toBeNull();
		expect(link?.getAttribute('href')).toBe('/tree/12345');
		expect(link?.getAttribute('target')).toBeNull();
		expect(link?.getAttribute('rel')).toBeNull();
		expect(link?.textContent).toBe('another tree');
	});

	it('renders replaces changes as an internal link to the replaced tree', () => {
		const changes: IChange[] = [
			{
				id: 'c1',
				tree_id: 'tree-1',
				name: 'replaces',
				value: '12345',
				added_at: Date.UTC(2024, 5, 1, 10, 0, 0) / 1000,
				added_by: 'missing-user'
			}
		];

		const { container } = render(ChangeList, {
			props: { changes }
		});

		const line = container.querySelector('.line-text');
		expect(line?.textContent?.replace(/\s+/g, ' ').trim()).toBe('Replaces tree 12345');

		const link = line?.querySelector('a');
		expect(link).not.toBeNull();
		expect(link?.getAttribute('href')).toBe('/tree/12345');
		expect(link?.textContent).toBe('12345');
	});
});
