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
				userName: 'John Doe',
				lines: ['Set "species" to "Quercus robur"']
			},
			{
				date: '2024-06-01',
				userName: 'John Doe',
				lines: ['Set "state" to "alive"', 'Removed "notes"']
			},
			{
				date: '2024-06-01',
				userName: 'Jane Smith',
				lines: ['Set "height" to "12"']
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
				userName: '(unknown user)',
				lines: ['Removed "notes"', 'Removed "address"']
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
				userName: '(unknown user)',
				lines: ['Set "height" to "10"']
			}
		]);
	});
});
