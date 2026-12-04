import { getTreeActors } from '$lib/api/trees';
import type { ISingleTree, IUserWithRights } from '$lib/types';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Actions from './Actions.svelte';

vi.mock('$lib/api/trees', () => ({
	getTreeActors: vi.fn()
}));

vi.mock('$lib/likes', () => ({
	like: vi.fn(),
	preloadMeLikes: vi.fn(),
	unlike: vi.fn()
}));

const mockedGetTreeActors = vi.mocked(getTreeActors);

const makeTree = (): ISingleTree => ({
	id: 'tree-1',
	lat: 40.18,
	lon: 44.51,
	address: null,
	species: 'Acer',
	notes: null,
	height: null,
	circumference: null,
	diameter: null,
	state: 'healthy',
	added_at: 1700000000,
	updated_at: 1700000000,
	added_by: 'u1',
	year: null,
	replaces: null,
	replaced_by: null,
	files: [],
	users: []
});

const makeActor = (id: string, name: string, picture: string): IUserWithRights => ({
	user: {
		id,
		name,
		email: `${id}@example.com`,
		picture,
		trees_count: 1,
		comments_count: 0,
		updates_count: 1,
		files_count: 0,
		last_active_at: 1700000000
	},
	roles: [],
	permissions: []
});

describe('Actions', () => {
	afterEach(() => {
		cleanup();
		vi.clearAllMocks();
	});

	it('displays default userpic when actor picture is empty or fails to load', async () => {
		mockedGetTreeActors.mockResolvedValue({
			status: 200,
			data: {
				users: [
					makeActor('u1', 'Alice', 'https://example.com/alice.jpg'),
					makeActor('u2', 'Bob', '')
				]
			}
		});

		const { container } = render(Actions, {
			props: { tree: makeTree() }
		});

		await waitFor(() => {
			expect(container.querySelectorAll('.actors .userpic')).toHaveLength(2);
		});

		const img = container.querySelector('.actors img');
		expect(img).not.toBeNull();
		expect(img?.getAttribute('src')).toBe('https://example.com/alice.jpg');

		const fallbacks = container.querySelectorAll('.actors .userpic-fallback.actor-pic');
		expect(fallbacks).toHaveLength(1);
		expect(fallbacks[0]?.textContent?.trim()).toBe('B');

		await fireEvent.error(img as HTMLImageElement);

		expect(container.querySelector('.actors img')).toBeNull();
		const allFallbacks = container.querySelectorAll('.actors .userpic-fallback.actor-pic');
		expect(allFallbacks).toHaveLength(2);
		expect(allFallbacks[0]?.textContent?.trim()).toBe('A');
		expect(allFallbacks[1]?.textContent?.trim()).toBe('B');
	});
});
