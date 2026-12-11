import { DEFAULT_BBOX } from '$lib/constants';
import { showError } from '$lib/errors';
import { locale } from '$lib/locale';
import type { ILatLng } from '$lib/types';
import { bboxCenter } from '$lib/utils/geo';
import { ls } from '$lib/utils/localStorage';

const STORE_ID = 'mapStore-v4';

export type IMapStore = {
	center: ILatLng;
	zoom: number;
	bearing: number;
};

const stored = ls.read<IMapStore>(STORE_ID);

export const hasStoredMapView = stored !== undefined;

const initial: IMapStore = stored || {
	center: bboxCenter(DEFAULT_BBOX),
	zoom: 15,
	bearing: 0
};

class MapStore {
	center = $state<ILatLng>(initial.center);
	zoom = $state<number>(initial.zoom);
	bearing = $state<number>(initial.bearing);

	private persist = () => {
		if (!ls.write(STORE_ID, { center: this.center, zoom: this.zoom, bearing: this.bearing })) {
			showError(locale.toastStorageError());
		}
	};

	set = (v: IMapStore) => {
		this.center = v.center;
		this.zoom = v.zoom;
		this.bearing = v.bearing;
		this.persist();
	};

	update = (fn: (v: IMapStore) => IMapStore) => {
		this.set(fn({ center: this.center, zoom: this.zoom, bearing: this.bearing }));
	};
}

export const mapStore = new MapStore();
