import { addUsers } from '$lib/stores/userStore';
import type { IChange } from '$lib/types';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import ChangeList from './ChangeList.svelte';

describe('ChangeList', () => {
	afterEach(() => {
		cleanup();
	});

	it('renders UserPic and falls back to capitalized initial on image error or missing user', async () => {
		addUsers([
			{
				id: 'u1',
				name: 'carol',
				email: 'carol@example.com',
				picture: 'https://example.com/carol.jpg',
				trees_count: 1,
				comments_count: 0,
				updates_count: 1,
				files_count: 0,
				last_active_at: 0
			}
		]);

		const changes = [
			{
				id: 'c1',
				tree_id: 'tree-1',
				name: 'height',
				value: '10',
				added_at: 0,
				added_by: 'u1'
			},
			{
				id: 'c2',
				tree_id: 'tree-1',
				name: 'species',
				value: 'Acer',
				added_at: 0,
				added_by: 'missing-user'
			}
		] as IChange[];

		const { container } = render(ChangeList, {
			props: { changes }
		});

		const img = container.querySelector('.userpic img');
		expect(img).not.toBeNull();
		expect(img?.getAttribute('src')).toBe('https://example.com/carol.jpg');

		const initialFallback = container.querySelectorAll('.userpic-fallback.history-pic');
		expect(initialFallback).toHaveLength(1);
		expect(initialFallback[0]?.textContent?.trim()).toBe('?');

		await fireEvent.error(img as HTMLImageElement);

		expect(container.querySelector('.userpic img')).toBeNull();
		const fallbacks = container.querySelectorAll('.userpic-fallback.history-pic');
		expect(fallbacks).toHaveLength(2);
		expect(fallbacks[0]?.textContent?.trim()).toBe('C');
		expect(fallbacks[1]?.textContent?.trim()).toBe('?');
	});
});
