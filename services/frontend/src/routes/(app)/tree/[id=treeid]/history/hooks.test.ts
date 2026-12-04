import { addUsers } from '$lib/stores/userStore';
import type { IChange } from '$lib/types';
import { describe, expect, it } from 'vitest';
import { format } from './hooks';

const makeChange = (overrides: Partial<IChange>): IChange => ({
	id: 'change-1',
	tree_id: 'tree-1',
	name: 'height',
	value: '1',
	added_at: 0,
	added_by: 'user-1',
	...overrides
});

describe('change-list/hooks', () => {
	it('groups changes by ISO date and user, sorted descending by date', () => {
		addUsers([
			{
				id: 'user-1',
				name: 'John Doe',
				picture: 'https://example.com/johndoe.jpg',
				email: 'john@example.com',
				trees_count: 0,
				comments_count: 0,
				updates_count: 0,
				files_count: 0,
				last_active_at: 0
			},
			{
				id: 'user-2',
				name: 'Jane Smith',
				picture: 'https://example.com/janesmith.jpg',
				email: 'jane@example.com',
				trees_count: 0,
				comments_count: 0,
				updates_count: 0,
				files_count: 0,
				last_active_at: 0
			}
		]);

		const day1Morning = Date.UTC(2024, 5, 1, 9, 0, 0) / 1000;
		const day1Evening = Date.UTC(2024, 5, 1, 18, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IChange[] = [
			makeChange({
				id: 'c1',
				name: 'state',
				value: 'alive',
				added_at: day1Morning,
				added_by: 'user-1'
			}),
			makeChange({
				id: 'c2',
				name: 'notes',
				value: '',
				added_at: day1Evening,
				added_by: 'user-1'
			}),
			makeChange({
				id: 'c3',
				name: 'height',
				value: '12',
				added_at: day1Morning,
				added_by: 'user-2'
			}),
			makeChange({
				id: 'c4',
				name: 'species',
				value: 'Quercus robur',
				added_at: day2,
				added_by: 'user-1'
			})
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-02',
				userId: 'user-1',
				userName: 'John Doe',
				lines: [{ text: 'Set "species" to "Quercus robur"' }]
			},
			{
				date: '2024-06-01',
				userId: 'user-1',
				userName: 'John Doe',
				lines: [{ text: 'Set "state" to "alive"' }, { text: 'Removed "notes"' }]
			},
			{
				date: '2024-06-01',
				userId: 'user-2',
				userName: 'Jane Smith',
				lines: [{ text: 'Set "height" to "12"' }]
			}
		]);
	});

	it('falls back to unknown user and formats removed nullish values', () => {
		const changes: IChange[] = [
			makeChange({
				id: 'c1',
				name: 'notes',
				value: null as unknown as string,
				added_at: Date.UTC(2024, 0, 15, 10, 0, 0) / 1000,
				added_by: 'missing-user'
			}),
			makeChange({
				id: 'c2',
				name: 'address',
				value: undefined as unknown as string,
				added_at: Date.UTC(2024, 0, 15, 11, 0, 0) / 1000,
				added_by: 'missing-user'
			})
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-01-15',
				userId: 'missing-user',
				userName: '(unknown user)',
				lines: [{ text: 'Removed "notes"' }, { text: 'Removed "address"' }]
			}
		]);
	});

	it('excludes thumbnail_id changes both alongside other changes and when alone in a group', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IChange[] = [
			makeChange({
				id: 'c1',
				name: 'thumbnail_id',
				value: 'thumb-1',
				added_at: day1,
				added_by: 'missing-user'
			}),
			makeChange({
				id: 'c2',
				name: 'height',
				value: '10',
				added_at: day1,
				added_by: 'missing-user'
			}),
			makeChange({
				id: 'c3',
				name: 'thumbnail_id',
				value: 'thumb-2',
				added_at: day2,
				added_by: 'missing-user'
			})
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-01',
				userId: 'missing-user',
				userName: '(unknown user)',
				lines: [{ text: 'Set "height" to "10"' }]
			}
		]);
	});

	it('excludes lon changes and formats lat as set new coordinates', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IChange[] = [
			makeChange({
				id: 'c1',
				name: 'lat',
				value: '40.1792',
				added_at: day1,
				added_by: 'missing-user'
			}),
			makeChange({
				id: 'c2',
				name: 'lon',
				value: '44.4991',
				added_at: day1,
				added_by: 'missing-user'
			}),
			makeChange({
				id: 'c3',
				name: 'height',
				value: '10',
				added_at: day1,
				added_by: 'missing-user'
			}),
			makeChange({
				id: 'c4',
				name: 'lon',
				value: '44.5000',
				added_at: day2,
				added_by: 'missing-user'
			})
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-01',
				userId: 'missing-user',
				userName: '(unknown user)',
				lines: [{ text: 'Set new coordinates' }, { text: 'Set "height" to "10"' }]
			}
		]);
	});

	it('formats non-empty osm_id as an OpenStreetMap node link and empty osm_id as removed', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;

		const changes: IChange[] = [
			makeChange({
				id: 'c1',
				name: 'osm_id',
				value: '13893913103',
				added_at: day1,
				added_by: 'missing-user'
			}),
			makeChange({
				id: 'c2',
				name: 'osm_id',
				value: '',
				added_at: day1,
				added_by: 'missing-user'
			})
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-01',
				userId: 'missing-user',
				userName: '(unknown user)',
				lines: [
					{
						text: 'Linked to OSM node',
						link: {
							label: '13893913103',
							href: 'https://www.openstreetmap.org/node/13893913103',
							external: true
						}
					},
					{ text: 'Removed "osm_id"' }
				]
			}
		]);
	});

	it('formats non-empty replaced_by as an internal link to the replacement tree and empty as removed', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;

		const changes: IChange[] = [
			makeChange({
				id: 'c1',
				name: 'replaced_by',
				value: '12345',
				added_at: day1,
				added_by: 'missing-user'
			}),
			makeChange({
				id: 'c2',
				name: 'replaced_by',
				value: '',
				added_at: day1,
				added_by: 'missing-user'
			})
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-01',
				userId: 'missing-user',
				userName: '(unknown user)',
				lines: [
					{
						text: 'Replaced this with',
						link: {
							label: 'another tree',
							href: '/tree/12345'
						}
					},
					{ text: 'Removed "replaced_by"' }
				]
			}
		]);
	});
});
