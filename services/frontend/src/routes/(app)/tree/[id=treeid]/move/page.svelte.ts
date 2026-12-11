import { mapMode } from '$lib/stores/mapMode';
import { getTree as getTreeApi, updateTreeLocation } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { moveOriginState } from '$lib/stores/moveOriginState.svelte.ts';
import { getTree } from '$lib/stores/treeStore.svelte';
import { goto, routes } from '$lib/routes';
import { roundCoord } from '$lib/utils/strings';
import { getDistance } from '$lib/utils';
import type { ILatLng } from '$lib/types';

export class PageState {
	id = $state<string>();
	tree = $derived(this.id ? getTree(this.id) : undefined);
	busy = $state(false);
	error = $state<string | undefined>(undefined);
	center = $state<ILatLng | undefined>(undefined);

	distance = $derived(
		this.tree && moveOriginState.origin && this.center
			? getDistance(moveOriginState.origin, this.center)
			: 0
	);

	init = (id: string) => {
		this.id = id;
		this.busy = false;
		this.error = undefined;
		this.center = undefined;

		mapMode.set('move');
		mapBus.on('center', this.handleCenter);

		getTreeApi(id).then((res) => {
			if (res.data) {
				this.center = { lat: res.data.lat, lng: res.data.lon };
				moveOriginState.origin = { lat: res.data.lat, lng: res.data.lon };
				mapBus.emit('move', { lat: res.data.lat, lng: res.data.lon });
			}
		});
	};

	destroy = () => {
		mapMode.set(undefined);
		moveOriginState.origin = undefined;
		mapBus.off('center', this.handleCenter);
	};

	private handleCenter = (ll: ILatLng) => {
		this.center = ll;
	};

	handleConfirm = async (id: string) => {
		if (!this.center) {
			return;
		}

		this.busy = true;
		this.error = undefined;

		const lat = roundCoord(this.center.lat);
		const lng = roundCoord(this.center.lng);

		const res = await updateTreeLocation(id, lat, lng);
		if (res.status >= 200 && res.status < 300) {
			goto(routes.treeDetails(id));
		} else {
			this.error = res.error?.description || 'Failed to move tree';
			this.busy = false;
		}
	};

	handleCancel = (id: string) => {
		goto(routes.treeDetails(id));
	};
}
