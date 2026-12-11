import { mapBus } from '$lib/buses/mapBus';
import { locationTracker } from './LocationTracker.svelte.ts';
import { locationStore } from '$lib/stores/locationStore.svelte';

class ComponentState {
	private stopWaiting: (() => void) | undefined;

	public get isTracking() {
		return locationTracker.isTracking;
	}

	public handleLocate = () => {
		const currentPos = locationStore.value;
		if (currentPos) {
			mapBus.emit('move', {
				lat: currentPos.lat,
				lng: currentPos.lng
			});
		} else {
			locationTracker.start();
			this.stopWaiting?.();
			this.stopWaiting = $effect.root(() => {
				$effect(() => {
					const pos = locationStore.value;
					if (pos) {
						mapBus.emit('move', {
							lat: pos.lat,
							lng: pos.lng
						});
						this.stopWaiting?.();
						this.stopWaiting = undefined;
					}
				});
			});
		}
	};
}

export const componentState = new ComponentState();
