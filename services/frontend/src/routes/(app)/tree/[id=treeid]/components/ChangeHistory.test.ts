import PLACEHOLDER from '$lib/assets/cat.jpeg';
import { addUsers } from '$lib/stores/userStore';
import type { IChange } from '$lib/types';
import { describe, expect, it } from 'vitest';
import { filter, format } from './ChangeHistory';

describe('ChangeHistory hooks', () => {
	it('should filter correctly', () => {
		const input = [
			{
				id: 'change1',
				tree_id: 'tree1',
				name: 'height',
				value: '1',
				added_at: 0,
				added_by: 'user1'
			},
			{
				id: 'change2',
				tree_id: 'tree1',
				name: 'diameter',
				value: '1',
				added_at: 0,
				added_by: 'user1'
			}
		] as IChange[];

		const filtered = filter(input, 'height');
		expect(filtered).toHaveLength(1);
		expect(filtered[0].name).toBe('height');
	});

	it('should format correctly', () => {
		addUsers([
			{
				id: 'user1',
				name: 'John Doe',
				picture: 'https://example.com/johndoe.jpg',
				email: 'john@example.com',
				trees_count: 0,
				comments_count: 0,
				updates_count: 0,
				files_count: 0,
				last_active_at: 0
			}
		]);

		const input = [
			{
				id: 'change1',
				tree_id: 'tree1',
				name: 'height',
				value: '1',
				added_at: 1745570403,
				added_by: 'user1'
			}
		] as IChange[];

		const res = format(input);

		expect(res).toStrictEqual([
			{
				date: '25.04.2025',
				value: '1',
				author: 'John Doe',
				authorId: 'user1',
				image: 'https://example.com/johndoe.jpg'
			}
		]);
	});

	it('should format unknown user without authorId', () => {
		const input = [
			{
				id: 'change2',
				tree_id: 'tree1',
				name: 'height',
				value: '2',
				added_at: 1745570403,
				added_by: 'missing-user'
			}
		] as IChange[];

		const res = format(input);

		expect(res).toStrictEqual([
			{
				date: '25.04.2025',
				value: '2',
				author: '(unknown user)',
				authorId: undefined,
				image: PLACEHOLDER
			}
		]);
	});
});
