import { beforeEach, describe, expect, it, vi } from 'vitest';
import { authStore } from './authStore.svelte';
import { settingsState } from './settings.svelte';

vi.mock('$lib/api/settings', () => ({
	getSettings: vi.fn()
}));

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

		expect(authStore.isAuthenticated).toBe(false);
		expect(authStore.hasPermission('tree:read')).toBe(true);
		expect(authStore.hasPermission('photo:read')).toBe(true);
		expect(authStore.hasPermission('comment:read')).toBe(true);
		expect(authStore.hasPermission('tree:create')).toBe(false);
	});

	it('denies all permissions to unauthenticated guests on private instances', () => {
		settingsState.isPrivate = true;

		expect(authStore.hasPermission('tree:read')).toBe(false);
		expect(authStore.hasPermission('photo:read')).toBe(false);
		expect(authStore.hasPermission('comment:read')).toBe(false);
		expect(authStore.hasPermission('tree:create')).toBe(false);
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

		expect(authStore.isAuthenticated).toBe(true);
		expect(authStore.hasPermission('tree:read')).toBe(true);
		expect(authStore.hasPermission('photo:read')).toBe(true);
		expect(authStore.hasPermission('tree:create')).toBe(true);
		expect(authStore.hasPermission('instance:manage')).toBe(false);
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

		expect(authStore.hasPermission('tree:read')).toBe(false);
		expect(authStore.hasPermission('photo:read')).toBe(false);
		expect(authStore.hasPermission('comment:read')).toBe(false);
	});

	it('updates auth state via update()', () => {
		authStore.set({
			token: 'tok',
			user: {
				id: '3',
				name: 'Carol',
				email: 'carol@example.com',
				picture: '',
				trees_count: 0,
				comments_count: 0,
				files_count: 0,
				last_active_at: 0
			},
			roles: ['user'],
			permissions: ['tree:read']
		});

		authStore.update((current) =>
			current ? { ...current, permissions: [...current.permissions, 'tree:create'] } : current
		);

		expect(authStore.hasPermission('tree:create')).toBe(true);
	});
});
