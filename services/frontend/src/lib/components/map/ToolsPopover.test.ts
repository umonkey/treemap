import { mapBus } from '$lib/buses/mapBus';
import { describe, expect, it } from 'vitest';
import { ToolsPopoverLogic } from './ToolsPopover.svelte.ts';

describe('ToolsPopoverLogic', () => {
	it('closes the popover and opens the download dialog', () => {
		const logic = new ToolsPopoverLogic();
		logic.open = true;

		logic.openDownload();

		expect(logic.open).toBe(false);
		expect(logic.downloadOpen).toBe(true);

		logic.closeDownload();
		expect(logic.downloadOpen).toBe(false);
	});

	it('tracks map bounds while subscribed', () => {
		const logic = new ToolsPopoverLogic();
		const cleanup = logic.subscribe();
		const bounds = { n: 41, e: 45, s: 40, w: 44, zoom: 16 };

		mapBus.emit('bounds', bounds);
		expect(logic.bounds).toEqual(bounds);

		cleanup();
		logic.bounds = undefined;
		mapBus.emit('bounds', { n: 42, e: 46, s: 41, w: 45, zoom: 17 });
		expect(logic.bounds).toBeUndefined();
	});
});
