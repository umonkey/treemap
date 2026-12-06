import { get } from 'svelte/store';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { authStore, hasPermission } from './authStore';
import { settingsState } from './settings.svelte';

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

vi.mock('$lib/utils/localStorage', () => ({
	ls: {
		read: vi.fn(() => undefined),
		write: vi.fn(() => true)
	}
}));

describe('authStore hasPermission', () => {
	beforeEach(() => {
		authStore.set(undefined);
		settingsState.isPrivate = false;
	});

	it('grants viewer permissions to unauthenticated guests on public instances', () => {
		settingsState.isPrivate = false;
		const check = get(hasPermission);

		expect(check('tree:read')).toBe(true);
		expect(check('photo:read')).toBe(true);
		expect(check('comment:read')).toBe(true);
		expect(check('tree:create')).toBe(false);
	});

	it('denies all permissions to unauthenticated guests on private instances', () => {
		settingsState.isPrivate = true;
		const check = get(hasPermission);

		expect(check('tree:read')).toBe(false);
		expect(check('photo:read')).toBe(false);
		expect(check('comment:read')).toBe(false);
		expect(check('tree:create')).toBe(false);
	});

	it('checks user permissions when authenticated regardless of instance privacy', () => {
		settingsState.isPrivate = true;
		authStore.set({
			token: 'tok',
			user: {
				id: '1',
				name: 'Alice',
				email: 'alice@example.com',
				picture: '',
				trees_count: 0,
				comments_count: 0,
				files_count: 0,
				last_active_at: 0
			},
			roles: ['user'],
			permissions: ['tree:read', 'photo:read', 'tree:create']
		});

		const check = get(hasPermission);
		expect(check('tree:read')).toBe(true);
		expect(check('photo:read')).toBe(true);
		expect(check('tree:create')).toBe(true);
		expect(check('instance:manage')).toBe(false);
	});

	it('denies all permissions to authenticated users with empty permissions', () => {
		settingsState.isPrivate = false;
		authStore.set({
			token: 'tok',
			user: {
				id: '2',
				name: 'Bob',
				email: 'bob@example.com',
				picture: '',
				trees_count: 0,
				comments_count: 0,
				files_count: 0,
				last_active_at: 0
			},
			roles: [],
			permissions: []
		});

		const check = get(hasPermission);
		expect(check('tree:read')).toBe(false);
		expect(check('photo:read')).toBe(false);
		expect(check('comment:read')).toBe(false);
	});
});
