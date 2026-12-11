import { describe, it, expect, beforeEach, vi } from 'vitest';
import { ContextMenuLogic } from './ContextMenu.svelte.ts';
import { downloadSearchTreesGeoJSON } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { menuBus } from '$lib/buses/menuBus';
import { showError } from '$lib/errors';
import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
import { searchStore } from '$lib/stores/searchStore.svelte';
import { saveBlob } from '$lib/utils/download';

vi.mock('$lib/routes', () => ({
	goto: vi.fn().mockResolvedValue(undefined)
}));

vi.mock('$lib/api/trees', () => ({
	downloadSearchTreesGeoJSON: vi.fn()
}));

vi.mock('$lib/utils/download', () => ({
	saveBlob: vi.fn()
}));

vi.mock('$lib/errors', () => ({
	showError: vi.fn()
}));

describe('ContextMenuLogic', () => {
	let logic: ContextMenuLogic;

	beforeEach(() => {
		vi.clearAllMocks();
		mapLayerStore.patch({
			missingHeight: false,
			missingDiameter: false,
			missingCircumference: false,
			missingObservations: false,
			missingPhotos: false
		});
		logic = new ContextMenuLogic();
	});

	it('opens the menu and stores the event position on a showMap event', () => {
		const cleanup = logic.subscribe();
		menuBus.emit('showMap', { lat: 40.1, lng: 44.5, x: 100, y: 200 });

		expect(logic.open).toBe(true);
		expect(logic.position).toEqual({ x: 100, y: 200 });

		cleanup();
	});

	it('opens the menu without a position (centered) when the event has no screen coordinates', () => {
		const cleanup = logic.subscribe();
		menuBus.emit('showMap', { lat: 40.1, lng: 44.5 });

		expect(logic.open).toBe(true);
		expect(logic.position).toBeUndefined();

		cleanup();
	});

	it('downloads the GeoJSON export for the viewport and combined query', async () => {
		const blob = new Blob(['{}'], { type: 'application/geo+json' });
		vi.mocked(downloadSearchTreesGeoJSON).mockResolvedValue({ status: 200, data: blob });

		const bounds = { n: 41, e: 45, s: 40, w: 44, zoom: 16 };
		searchStore.set('liriodendron');
		mapLayerStore.patch({ missingHeight: true });

		const cleanup = logic.subscribe();
		mapBus.emit('bounds', bounds);
		logic.open = true;

		await logic.handleDownload();

		expect(logic.open).toBe(false);
		expect(downloadSearchTreesGeoJSON).toHaveBeenCalledWith('liriodendron no:height', 16, bounds);
		expect(saveBlob).toHaveBeenCalledWith(blob, 'trees.geojson');
		expect(showError).not.toHaveBeenCalled();

		cleanup();
		searchStore.set(undefined);
		mapLayerStore.patch({ missingHeight: false });
	});

	it('shows the error description and saves nothing when the export fails', async () => {
		const error = { code: 'internal', description: 'Export failed' };
		vi.mocked(downloadSearchTreesGeoJSON).mockResolvedValue({ status: 500, error });

		await logic.handleDownload();

		expect(showError).toHaveBeenCalledWith('Export failed');
		expect(saveBlob).not.toHaveBeenCalled();
	});
});
