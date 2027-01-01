import { beforeEach, describe, expect, it, vi } from 'vitest';
import { getExportFiles } from '$lib/api/export';
import { downloadSearchTreesGeoJSON } from '$lib/api/trees';
import { showError } from '$lib/errors';
import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
import { searchStore } from '$lib/stores/searchStore.svelte';
import { saveBlob } from '$lib/utils/download';
import { countVisibleTrees, DownloadDataDialogLogic } from './DownloadDataDialog.svelte.ts';

vi.mock('$lib/api/export', () => ({
	getExportFiles: vi.fn()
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

describe('countVisibleTrees', () => {
	const trees = [
		{ lat: 40.2, lon: 44.5, url: '/tree/1' },
		{ lat: 40.4, lon: 44.6, url: '/tree/2' },
		{ lat: 40.9, lon: 44.9, url: '/tree/3' }
	];

	it('counts only trees inside the bounds', () => {
		expect(countVisibleTrees({ n: 40.5, e: 44.7, s: 40.1, w: 44.4 }, trees)).toBe(2);
	});

	it('counts all trees when bounds are unavailable', () => {
		expect(countVisibleTrees(undefined, trees)).toBe(3);
	});
});

describe('DownloadDataDialogLogic', () => {
	let logic: DownloadDataDialogLogic;

	beforeEach(() => {
		vi.clearAllMocks();
		searchStore.set(undefined);
		mapLayerStore.patch({
			missingHeight: false,
			missingDiameter: false,
			missingCircumference: false,
			missingObservations: false,
			missingPhotos: false
		});
		logic = new DownloadDataDialogLogic();
	});

	it('loads recent database dumps', async () => {
		vi.mocked(getExportFiles).mockResolvedValue({
			status: 200,
			data: {
				files: [
					{ name: 'yerevan-2027-01-01.sqlite.gz', url: 'https://example.test/dump', size: 1024 }
				]
			}
		});

		await logic.reload();

		expect(logic.loading).toBe(false);
		expect(logic.files).toEqual([
			{ name: 'yerevan-2027-01-01.sqlite.gz', url: 'https://example.test/dump', size: 1024 }
		]);
		expect(logic.error).toBeUndefined();
	});

	it('stores the error when loading dumps fails', async () => {
		const error = { code: 'internal', description: 'Failed to list exports' };
		vi.mocked(getExportFiles).mockResolvedValue({ status: 500, error });

		await logic.reload();

		expect(logic.files).toEqual([]);
		expect(logic.error).toEqual(error);
	});

	it('exports the viewport GeoJSON using the combined query', async () => {
		const blob = new Blob(['{}'], { type: 'application/geo+json' });
		vi.mocked(downloadSearchTreesGeoJSON).mockResolvedValue({ status: 200, data: blob });

		const bounds = { n: 41, e: 45, s: 40, w: 44, zoom: 16 };
		searchStore.set('liriodendron');
		mapLayerStore.patch({ missingHeight: true });

		await logic.exportGeoJSON(bounds);

		expect(downloadSearchTreesGeoJSON).toHaveBeenCalledWith('liriodendron no:height', 16, bounds);
		expect(saveBlob).toHaveBeenCalledWith(blob, 'trees.geojson');
		expect(showError).not.toHaveBeenCalled();
		expect(logic.exporting).toBe(false);
	});

	it('shows an error and saves nothing when the GeoJSON export fails', async () => {
		const error = { code: 'internal', description: 'Export failed' };
		vi.mocked(downloadSearchTreesGeoJSON).mockResolvedValue({ status: 500, error });

		await logic.exportGeoJSON({ n: 41, e: 45, s: 40, w: 44, zoom: 16 });

		expect(showError).toHaveBeenCalledWith('Export failed');
		expect(saveBlob).not.toHaveBeenCalled();
	});
});
