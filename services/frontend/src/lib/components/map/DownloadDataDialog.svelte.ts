import { getExportFiles } from '$lib/api/export';
import { downloadSearchTreesGeoJSON } from '$lib/api/trees';
import { showError } from '$lib/errors';
import { combineQuery, mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
import type { IMapPoi } from '$lib/stores/mapPoi.svelte';
import { searchStore } from '$lib/stores/searchStore.svelte';
import type { IBounds, IError, IExportFile } from '$lib/types';
import { saveBlob } from '$lib/utils/download';

export const countVisibleTrees = (bounds: IBounds | undefined, trees: IMapPoi[]): number => {
	if (!bounds) {
		return trees.length;
	}

	return trees.filter(
		(tree) =>
			tree.lat >= bounds.s && tree.lat <= bounds.n && tree.lon >= bounds.w && tree.lon <= bounds.e
	).length;
};

export class DownloadDataDialogLogic {
	loading = $state(true);
	files = $state<IExportFile[]>([]);
	error = $state<IError | undefined>(undefined);
	exporting = $state(false);

	reload = async () => {
		try {
			this.loading = true;

			const { status, data, error: err } = await getExportFiles();

			if (status === 200 && data) {
				this.files = data.files;
				this.error = undefined;
			} else {
				this.files = [];
				this.error = err;
			}
		} finally {
			this.loading = false;
		}
	};

	exportGeoJSON = async (bounds?: IBounds) => {
		if (this.exporting) {
			return;
		}

		this.exporting = true;

		try {
			const query = combineQuery(searchStore.value, mapLayerStore.missingQuery) ?? '';

			const res = await downloadSearchTreesGeoJSON(query, bounds?.zoom, bounds);

			if (res.error) {
				showError(res.error.description);
			} else if (res.status === 200 && res.data) {
				saveBlob(res.data, 'trees.geojson');
			}
		} finally {
			this.exporting = false;
		}
	};
}
