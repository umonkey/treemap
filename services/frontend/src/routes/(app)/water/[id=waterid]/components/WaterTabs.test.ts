import { describe, it, expect } from 'vitest';
import { activeWaterTab, waterTabs } from './WaterTabs.svelte.ts';

describe('waterTabs', () => {
	it('returns the tab definitions in display order', () => {
		expect(waterTabs('1').map((tab) => tab.id)).toEqual([
			'preview',
			'photos',
			'comments',
			'history'
		]);
	});

	it('omits the photos tab when the user cannot read photos', () => {
		expect(waterTabs('1', false).map((tab) => tab.id)).toEqual(['preview', 'comments', 'history']);
	});
});

describe('activeWaterTab', () => {
	it('finds the photos tab and returns its suffix', () => {
		expect(activeWaterTab('/water/1/photos', '1')?.suffix).toBe('/photos');
	});

	it('finds the preview tab and returns an empty suffix', () => {
		expect(activeWaterTab('/water/1', '1')?.suffix).toBe('');
	});

	it('returns undefined for a non-tab sub-page', () => {
		expect(activeWaterTab('/water/1/edit', '1')).toBeUndefined();
	});

	it('returns undefined when the pathname belongs to another source', () => {
		expect(activeWaterTab('/water/2/photos', '1')).toBeUndefined();
	});

	it('returns undefined for the photos tab when the user cannot read photos', () => {
		expect(activeWaterTab('/water/1/photos', '1', false)).toBeUndefined();
	});
});
