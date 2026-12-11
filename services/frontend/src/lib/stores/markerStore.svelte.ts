// This store contains markers that should be displayed on the map.
// It serves as a cache when the user goes back to the map view,
// but we didn't yet request any markers.

import type { ITree } from '$lib/types';

class MarkerStore {
	value = $state.raw<ITree[]>([]);

	set = (v: ITree[]) => {
		this.value = v;
	};
}

export const markerStore = new MarkerStore();
