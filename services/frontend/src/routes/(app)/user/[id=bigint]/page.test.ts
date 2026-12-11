import { routes } from '$lib/routes';
import { authStore } from '$lib/stores/authStore.svelte';
import type { IUserWithRights } from '$lib/types';
import { cleanup, render } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Page from './+page.svelte';
import { USER_CONTEXT_KEY } from './layout.svelte.ts';

vi.mock('$lib/api/users', () => ({
	getUserHeatMap: vi.fn().mockResolvedValue({ status: 200, data: { heatmap: [] } })
}));

const makeUserWithRights = (id = '42'): IUserWithRights => ({
	user: {
		id,
		name: 'Alice',
		email: 'alice@example.com',
		picture: '',
		trees_count: 15,
		comments_count: 7,
		files_count: 9,
		last_active_at: 1700000000
	},
	roles: ['Scientist', 'Mapper'],
	permissions: []
});

describe('user info page', () => {
	afterEach(() => {
		cleanup();
		authStore.set(undefined);
	});

	it('renders user details table and disabled Like/Edit buttons for another user', () => {
		const userWithRights = makeUserWithRights('42');
		const context = new Map([[USER_CONTEXT_KEY, { userWithRights }]]);

		const { getByText, container } = render(Page, { context });

		expect(getByText('Alice')).toBeTruthy();
		expect(getByText('Scientist, Mapper')).toBeTruthy();
		expect(getByText('15')).toBeTruthy();
		expect(getByText('7')).toBeTruthy();

		const likeBtn = getByText('Like').closest('button');
		expect(likeBtn?.disabled).toBe(true);

		const editBtn = getByText('Edit').closest('button');
		expect(editBtn?.disabled).toBe(true);
		expect(container.querySelector(`a[href="${routes.settings()}"]`)).toBeNull();
	});

	it('renders a copyable object id row', () => {
		const userWithRights = makeUserWithRights('42');
		const context = new Map([[USER_CONTEXT_KEY, { userWithRights }]]);

		const { getByText } = render(Page, { context });

		const row = getByText('Object ID').closest('tr');
		expect(row?.querySelector('td button')?.textContent?.trim()).toBe('42');
	});

	it('renders Edit as a link to settings when viewing own profile', () => {
		const userWithRights = makeUserWithRights('42');
		authStore.set({
			token: 'tok',
			user: userWithRights.user,
			roles: userWithRights.roles,
			permissions: []
		});

		const context = new Map([[USER_CONTEXT_KEY, { userWithRights }]]);
		const { container } = render(Page, { context });

		const editLink = container.querySelector(`a[href="${routes.settings()}"]`);
		expect(editLink).not.toBeNull();
		expect(editLink?.textContent).toContain('Edit');
	});
});
