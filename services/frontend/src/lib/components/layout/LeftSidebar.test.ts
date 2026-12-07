import { settingsState } from '$lib/stores/settings.svelte';
import { cleanup, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import LeftSidebar from './LeftSidebar.svelte';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

describe('LeftSidebar', () => {
	beforeEach(() => {
		settingsState.name = '';
	});

	afterEach(() => {
		cleanup();
	});

	it('shows the instance name from the settings', () => {
		settingsState.name = 'Yerevan Trees';

		render(LeftSidebar);

		expect(screen.getByText('Yerevan Trees')).toBeTruthy();
	});

	it('shows no name before the settings load', () => {
		render(LeftSidebar);

		expect(screen.queryByText('Trees of Yerevan')).toBeNull();
	});
});
