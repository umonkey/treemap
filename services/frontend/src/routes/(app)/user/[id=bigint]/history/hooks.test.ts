import type { IChange } from '$lib/types';
import { describe, expect, it } from 'vitest';
import { format } from './hooks';

const makeChange = (overrides: Partial<IChange>): IChange => ({
	id: 'change-1',
	tree_id: '100',
	name: 'height',
	value: '1',
	added_at: 0,
	added_by: 'user-1',
	...overrides
});

describe('user-history/hooks', () => {
	it('groups changes by ISO date and tree_id, sorted descending by date', () => {
		const day1Morning = Date.UTC(2024, 5, 1, 9, 0, 0) / 1000;
		const day1Evening = Date.UTC(2024, 5, 1, 18, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IChange[] = [
			makeChange({
				id: 'c1',
				tree_id: '100',
				name: 'state',
				value: 'alive',
				added_at: day1Morning
			}),
			makeChange({
				id: 'c2',
				tree_id: '100',
				name: 'notes',
				value: '',
				added_at: day1Evening
			}),
			makeChange({
				id: 'c3',
				tree_id: '200',
				name: 'height',
				value: '12',
				added_at: day1Morning
			}),
			makeChange({
				id: 'c4',
				tree_id: '100',
				name: 'species',
				value: 'Quercus robur',
				added_at: day2
			})
		];

		expect(format(changes)).toStrictEqual([
			{
				date: '2024-06-02',
				treeId: '100',
				lines: [{ text: 'Set "species" to "Quercus robur"' }]
			},
			{
				date: '2024-06-01',
				treeId: '100',
				lines: [{ text: 'Set "state" to "alive"' }, { text: 'Removed "notes"' }]
			},
			{
				date: '2024-06-01',
				treeId: '200',
				lines: [{ text: 'Set "height" to "12"' }]
			}
		]);
	});

	it('skips thumbnail_id and lon, and formats lat, osm_id, and replaced_by', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;

		const changes: IChange[] = [
			makeChange({ id: 'c1', tree_id: '10', name: 'thumbnail_id', value: 't1', added_at: day1 }),
			makeChange({ id: 'c2', tree_id: '10', name: 'lon', value: '44.5', added_at: day1 }),
			makeChange({ id: 'c3', tree_id: '10', name: 'lat', value: '40.1', added_at: day1 }),
			makeChange({ id: 'c4', tree_id: '10', name: 'osm_id', value: '999', added_at: day1 }),
			makeChange({ id: 'c5', tree_id: '10', name: 'replaced_by', value: '20', added_at: day1 })
		];

		expect(format(changes)).toStrictEqual([
			{
				date: '2024-06-01',
				treeId: '10',
				lines: [
					{ text: 'Set new coordinates' },
					{
						text: 'Linked to OSM node',
						link: {
							label: '999',
							href: 'https://www.openstreetmap.org/node/999',
							external: true
						}
					},
					{
						text: 'Replaced this with',
						link: {
							label: 'another tree',
							href: '/tree/20'
						}
					}
				]
			}
		]);
	});
});
