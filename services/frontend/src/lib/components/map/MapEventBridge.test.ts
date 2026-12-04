import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import type { Map } from 'maplibre-gl';
import { MapEventBridge } from './MapEventBridge.svelte.ts';
import { mapBus } from '$lib/buses/mapBus';

describe('MapEventBridge', () => {
	let bridge: MapEventBridge;
	let easeTo: ReturnType<typeof vi.fn>;
	let cleanup: (() => void) | undefined;

	beforeEach(() => {
		bridge = new MapEventBridge();
		easeTo = vi.fn();
		cleanup = bridge.init({ easeTo } as unknown as Map);
	});

	afterEach(() => {
		cleanup?.();
		cleanup = undefined;
	});

	it('calls map.easeTo when move event is emitted', () => {
		const coords = { lat: 40.1792, lng: 44.4991 };
		mapBus.emit('move', coords);

		expect(easeTo).toHaveBeenCalledTimes(1);
		expect(easeTo).toHaveBeenCalledWith({ center: [coords.lng, coords.lat] });
	});

	it('deduplicates consecutive move events to identical coordinates', () => {
		const coords = { lat: 40.1792, lng: 44.4991 };
		mapBus.emit('move', coords);
		mapBus.emit('move', { ...coords });

		expect(easeTo).toHaveBeenCalledTimes(1);
	});

	it('deduplicates consecutive move events within 1e-5 degrees', () => {
		mapBus.emit('move', { lat: 40.1792, lng: 44.4991 });
		mapBus.emit('move', { lat: 40.179205, lng: 44.499105 });

		expect(easeTo).toHaveBeenCalledTimes(1);
	});

	it('calls easeTo again when moving to a different location', () => {
		const first = { lat: 40.1792, lng: 44.4991 };
		const second = { lat: 40.185, lng: 44.51 };

		mapBus.emit('move', first);
		mapBus.emit('move', second);

		expect(easeTo).toHaveBeenCalledTimes(2);
		expect(easeTo).toHaveBeenNthCalledWith(1, { center: [first.lng, first.lat] });
		expect(easeTo).toHaveBeenNthCalledWith(2, { center: [second.lng, second.lat] });
	});

	it('stops listening to move events after cleanup', () => {
		cleanup?.();
		cleanup = undefined;

		mapBus.emit('move', { lat: 40.1792, lng: 44.4991 });

		expect(easeTo).not.toHaveBeenCalled();
	});
});
