import { locale as appLocale } from '$lib/locale';
import { settingsState } from '$lib/stores/settings.svelte';
import { cleanup, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { locale } from './AccessWall.lang';
import AccessWall from './AccessWall.svelte';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

describe('AccessWall', () => {
	beforeEach(() => {
		settingsState.name = '';
		settingsState.description = '';
	});

	afterEach(() => {
		cleanup();
	});

	it('renders the sign-in wall when mode is unauthenticated', () => {
		render(AccessWall, { mode: 'unauthenticated' });

		expect(screen.getByRole('heading', { name: locale.fallbackTitle() })).toBeTruthy();
		expect(screen.getByText(locale.unauthenticatedPrompt())).toBeTruthy();
		expect(screen.getByRole('button', { name: appLocale.signInWithGoogle() })).toBeTruthy();
		expect(screen.queryByRole('button', { name: appLocale.signOut() })).toBeNull();
	});

	it('renders the access-denied wall with sign-out button when mode is forbidden', () => {
		render(AccessWall, { mode: 'forbidden' });

		expect(screen.getByRole('heading', { name: locale.forbiddenTitle() })).toBeTruthy();
		expect(screen.getByText(locale.forbiddenPrompt())).toBeTruthy();
		expect(screen.getByRole('button', { name: appLocale.signOut() })).toBeTruthy();
		expect(screen.queryByRole('button', { name: appLocale.signInWithGoogle() })).toBeNull();
	});

	it('displays the configured instance name and description when present', () => {
		settingsState.name = 'Yerevan Trees';
		settingsState.description = 'Community tree map';

		render(AccessWall, { mode: 'forbidden' });

		expect(screen.getByRole('heading', { name: 'Yerevan Trees' })).toBeTruthy();
		expect(screen.getByText('Community tree map')).toBeTruthy();
	});

	it('renders the missing-instance wall without auth actions when mode is missing', () => {
		settingsState.name = 'Stale Name';
		settingsState.description = 'Stale Description';

		render(AccessWall, { mode: 'missing' });

		expect(screen.getByRole('heading', { name: locale.missingTitle() })).toBeTruthy();
		expect(screen.getByText(new RegExp('vladimir@kanachyerevan\\.am'))).toBeTruthy();
		expect(screen.queryByText('Stale Name')).toBeNull();
		expect(screen.queryByText('Stale Description')).toBeNull();
		expect(screen.queryByRole('button', { name: appLocale.signInWithGoogle() })).toBeNull();
		expect(screen.queryByRole('button', { name: appLocale.signOut() })).toBeNull();
	});
});
