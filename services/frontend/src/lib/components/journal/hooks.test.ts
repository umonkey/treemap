import { locale as appLocale } from '$lib/locale';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IHistoryChange } from '$lib/types';
import { describe, expect, it } from 'vitest';
import { format } from './hooks';
import { locale } from './lang';

const makeChange = (overrides: Partial<IHistoryChange> = {}): IHistoryChange => ({
	id: 'change-1',
	name: 'height',
	value: '1',
	added_at: 0,
	added_by: 'user-1',
	...overrides
});

describe('journal/hooks', () => {
	it('groups changes by ISO date and user, sorted descending by date', () => {
		userStore.add([
			{
				id: 'user-1',
				name: 'John Doe',
				picture: 'https://example.com/johndoe.jpg',
				email: 'john@example.com',
				trees_count: 0,
				comments_count: 0,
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
				files_count: 0,
				last_active_at: 0
			}
		]);

		const day1Morning = Date.UTC(2024, 5, 1, 9, 0, 0) / 1000;
		const day1Evening = Date.UTC(2024, 5, 1, 18, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IHistoryChange[] = [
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
				lines: [{ text: 'Identified as', emphasis: 'Quercus robur' }]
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
				lines: [{ text: 'Height set to 12 m' }]
			}
		]);
	});

	it('falls back to unknown user and formats removed nullish values', () => {
		const changes: IHistoryChange[] = [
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

	it('excludes thumbnail_id and thumbnail_file_id changes both alongside other changes and when alone', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IHistoryChange[] = [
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
			}),
			makeChange({
				id: 'c4',
				name: 'thumbnail_file_id',
				value: 'file-1',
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
				lines: [{ text: 'Height set to 10 m' }]
			}
		]);
	});

	it('excludes lon changes and formats lat as set new coordinates', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IHistoryChange[] = [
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
				lines: [{ text: 'Set new coordinates' }, { text: 'Height set to 10 m' }]
			}
		]);
	});

	it('formats non-empty osm_id as an OpenStreetMap node link and empty osm_id as removed', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IHistoryChange[] = [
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
				added_at: day2,
				added_by: 'missing-user'
			})
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-02',
				userId: 'missing-user',
				userName: '(unknown user)',
				lines: [{ text: 'Removed "osm_id"' }]
			},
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
					}
				]
			}
		]);
	});

	it('formats non-empty replaced_by as an internal link to the replacement tree and empty as removed', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const changes: IHistoryChange[] = [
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
				added_at: day2,
				added_by: 'missing-user'
			})
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-02',
				userId: 'missing-user',
				userName: '(unknown user)',
				lines: [{ text: 'Removed "replaced_by"' }]
			},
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
					}
				]
			}
		]);
	});

	it('formats species, dimensions, address, replaces, and year', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;

		const changes: IHistoryChange[] = [
			makeChange({ id: 'c1', name: 'species', value: 'Liquidambar', added_at: day1 }),
			makeChange({ id: 'c2', name: 'height', value: '1.0', added_at: day1 }),
			makeChange({ id: 'c3', name: 'circumference', value: '1.0', added_at: day1 }),
			makeChange({ id: 'c4', name: 'diameter', value: '2.5', added_at: day1 }),
			makeChange({ id: 'c5', name: 'address', value: 'Teryan street', added_at: day1 }),
			makeChange({ id: 'c6', name: 'replaces', value: '12345', added_at: day1 }),
			makeChange({ id: 'c7', name: 'year', value: '2026', added_at: day1 })
		];

		const formatted = format(changes);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-01',
				userId: 'user-1',
				userName: 'John Doe',
				lines: [
					{ text: 'Identified as', emphasis: 'Liquidambar' },
					{ text: 'Height set to 1.0 m' },
					{ text: 'Girth set to 100 cm' },
					{ text: 'Crown spread set to 2.5 m' },
					{ text: 'Address set to Teryan street' },
					{
						text: 'Replaces tree',
						link: {
							label: '12345',
							href: '/tree/12345'
						}
					},
					{ text: 'Planting date set to 2026' }
				]
			}
		]);
	});

	it('formats water source status changes through waterStatus labels', () => {
		const groups = format([makeChange({ name: 'status', value: 'dead' })]);

		expect(groups[0].lines[0].text).toBe(locale.statusSetTo(appLocale.waterStatus('dead')));
	});

	it('formats description changes using setDescription', () => {
		const groups = format([makeChange({ name: 'description', value: 'Broken branch' })]);

		expect(groups[0].lines[0].text).toBe(locale.setDescription('Broken branch'));
	});

	it('keeps only the latest change for a property changed multiple times on the same day by the same user regardless of input order', () => {
		const morning = Date.UTC(2024, 5, 1, 9, 0, 0) / 1000;
		const noon = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;
		const evening = Date.UTC(2024, 5, 1, 18, 0, 0) / 1000;

		const ascending = format([
			makeChange({ id: 'c1', name: 'height', value: '5', added_at: morning }),
			makeChange({ id: 'c2', name: 'height', value: '8', added_at: noon }),
			makeChange({ id: 'c3', name: 'height', value: '12', added_at: evening })
		]);

		const unsorted = format([
			makeChange({ id: 'c2', name: 'height', value: '8', added_at: noon }),
			makeChange({ id: 'c3', name: 'height', value: '12', added_at: evening }),
			makeChange({ id: 'c1', name: 'height', value: '5', added_at: morning })
		]);

		const expected = [
			{
				date: '2024-06-01',
				userId: 'user-1',
				userName: 'John Doe',
				lines: [{ text: 'Height set to 12 m' }]
			}
		];

		expect(ascending).toStrictEqual(expected);
		expect(unsorted).toStrictEqual(expected);
	});

	it('keeps only the latest change across users on the same day and omits users with no remaining changes', () => {
		const morning = Date.UTC(2024, 5, 1, 9, 0, 0) / 1000;
		const evening = Date.UTC(2024, 5, 1, 18, 0, 0) / 1000;

		const formatted = format([
			makeChange({
				id: 'c1',
				name: 'height',
				value: '5',
				added_at: morning,
				added_by: 'user-1'
			}),
			makeChange({
				id: 'c2',
				name: 'height',
				value: '14',
				added_at: evening,
				added_by: 'user-2'
			})
		]);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-01',
				userId: 'user-2',
				userName: 'Jane Smith',
				lines: [{ text: 'Height set to 14 m' }]
			}
		]);
	});

	it('preserves changes to the same property on different days', () => {
		const day1 = Date.UTC(2024, 5, 1, 12, 0, 0) / 1000;
		const day2 = Date.UTC(2024, 5, 2, 12, 0, 0) / 1000;

		const formatted = format([
			makeChange({ id: 'c1', name: 'height', value: '5', added_at: day1 }),
			makeChange({ id: 'c2', name: 'height', value: '10', added_at: day2 })
		]);

		expect(formatted).toStrictEqual([
			{
				date: '2024-06-02',
				userId: 'user-1',
				userName: 'John Doe',
				lines: [{ text: 'Height set to 10 m' }]
			},
			{
				date: '2024-06-01',
				userId: 'user-1',
				userName: 'John Doe',
				lines: [{ text: 'Height set to 5 m' }]
			}
		]);
	});
});
