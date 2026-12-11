import type { IMyPosition } from '$lib/types';

/**
 * The user's current location, updated by LocationTracker.
 * This is transient and not persisted to localStorage.
 */
class LocationStore {
	value = $state<IMyPosition | null>(null);

	set = (v: IMyPosition | null) => {
		this.value = v;
	};
}

export const locationStore = new LocationStore();
