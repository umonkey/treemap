import { routes } from '$lib/routes';
import { authStore } from '$lib/stores/authStore.svelte';
import type { IUserRead } from '$lib/types';
import { cleanup, render } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Page from './+page.svelte';
import { USER_CONTEXT_KEY } from './layout.svelte.ts';

vi.mock('$lib/api/users', () => ({
	getUserHeatMap: vi.fn().mockResolvedValue({ status: 200, data: { heatmap: [] } })
}));

const makeUser = (id = '42'): IUserRead => ({
	id,
	name: 'Alice',
	picture: '',
	trees_count: 15,
	comments_count: 7,
	files_count: 9
});

describe('user info page', () => {
	afterEach(() => {
		cleanup();
		authStore.set(undefined);
	});

	it('renders user details table and disabled Like/Edit buttons for another user', () => {
		const context = new Map([[USER_CONTEXT_KEY, { user: makeUser('42') }]]);

		const { getByText, container } = render(Page, { context });

		expect(getByText('Alice')).toBeTruthy();
		expect(getByText('15')).toBeTruthy();
		expect(getByText('7')).toBeTruthy();

		const likeBtn = getByText('Like').closest('button');
		expect(likeBtn?.disabled).toBe(true);

		const editBtn = getByText('Edit').closest('button');
		expect(editBtn?.disabled).toBe(true);
		expect(container.querySelector(`a[href="${routes.settings()}"]`)).toBeNull();
	});

	it('does not render a roles row on the public profile', () => {
		const context = new Map([[USER_CONTEXT_KEY, { user: makeUser('42') }]]);

		const { queryByText } = render(Page, { context });

		expect(queryByText('Roles')).toBeNull();
	});

	it('renders a copyable object id row', () => {
		const context = new Map([[USER_CONTEXT_KEY, { user: makeUser('42') }]]);

		const { getByText } = render(Page, { context });

		const row = getByText('Object ID').closest('tr');
		expect(row?.querySelector('td button')?.textContent?.trim()).toBe('42');
	});

	it('renders Edit as a link to settings when viewing own profile', () => {
		authStore.set({
			token: 'tok',
			user: {
				...makeUser('42'),
				email: 'alice@example.com',
				last_active_at: 1700000000
			},
			roles: [],
			permissions: []
		});

		const context = new Map([[USER_CONTEXT_KEY, { user: makeUser('42') }]]);
		const { container } = render(Page, { context });

		const editLink = container.querySelector(`a[href="${routes.settings()}"]`);
		expect(editLink).not.toBeNull();
		expect(editLink?.textContent).toContain('Edit');
	});
});
