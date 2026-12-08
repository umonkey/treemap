import { describe, it, expect } from 'vitest';
import { activeAlertTab, alertTabs } from './AlertTabs.svelte.ts';

describe('alertTabs', () => {
	it('returns the tab definitions in display order', () => {
		expect(alertTabs('1').map((tab) => tab.id)).toEqual(['info', 'photos', 'comments', 'history']);
	});

	it('omits the photos tab when the user cannot read photos', () => {
		expect(alertTabs('1', false).map((tab) => tab.id)).toEqual(['info', 'comments', 'history']);
	});
});

describe('activeAlertTab', () => {
	it('finds the photos tab and returns its suffix', () => {
		expect(activeAlertTab('/alert/1/photos', '1')?.suffix).toBe('/photos');
	});

	it('finds the info tab and returns an empty suffix', () => {
		expect(activeAlertTab('/alert/1', '1')?.suffix).toBe('');
	});

	it('finds the comments tab and returns its suffix', () => {
		expect(activeAlertTab('/alert/1/comments', '1')?.suffix).toBe('/comments');
	});

	it('finds the history tab and returns its suffix', () => {
		expect(activeAlertTab('/alert/1/history', '1')?.suffix).toBe('/history');
	});

	it('returns undefined for a non-tab sub-page', () => {
		expect(activeAlertTab('/alert/1/edit', '1')).toBeUndefined();
	});

	it('returns undefined when the pathname belongs to another alert', () => {
		expect(activeAlertTab('/alert/2/photos', '1')).toBeUndefined();
	});

	it('returns undefined for the photos tab when the user cannot read photos', () => {
		expect(activeAlertTab('/alert/1/photos', '1', false)).toBeUndefined();
	});
});
