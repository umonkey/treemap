import { downloadSearchTreesGeoJSON } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { menuBus, type IMapMenuEvent } from '$lib/buses/menuBus';
import type { IContextMenuPosition } from '$lib/components/menu/BaseContextMenu.svelte.ts';
import { showError } from '$lib/errors';
import { goto } from '$lib/routes';
import { combineQuery, mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
import { searchStore } from '$lib/stores/searchStore.svelte';
import type { IBounds, ILatLng } from '$lib/types';
import { saveBlob } from '$lib/utils/download';

export class ContextMenuLogic {
	open = $state(false);

	private coords: ILatLng | undefined = undefined;
	position = $state<IContextMenuPosition | undefined>(undefined);
	private bounds = $state<IBounds | undefined>(undefined);

	private handleShow = (event: IMapMenuEvent) => {
		console.debug(`Showing menu for ${event.lat},${event.lng}`);
		this.coords = { lat: event.lat, lng: event.lng };
		this.position =
			event.x !== undefined && event.y !== undefined ? { x: event.x, y: event.y } : undefined;
		this.open = true;
	};

	private handleBounds = (bounds: IBounds) => {
		this.bounds = bounds;
	};

	public handleClose = () => {
		this.open = false;
	};

	public handleNavigate = async (url: string) => {
		this.open = false;

		if (this.coords) {
			mapBus.emit('move', this.coords);
		}

		await goto(url);
	};

	public handleCopyCoordinates = async () => {
		if (!this.coords) {
			return;
		}

		try {
			await navigator.clipboard.writeText(`${this.coords.lat},${this.coords.lng}`);
		} catch (e) {
			console.error('Failed to copy coordinates to clipboard', e);
		} finally {
			this.open = false;
		}
	};

	public handleDownload = async () => {
		this.open = false;

		const res = await downloadSearchTreesGeoJSON(
			combineQuery(searchStore.value, mapLayerStore.missingQuery) ?? '',
			this.bounds?.zoom,
			this.bounds
		);

		if (res.error) {
			showError(res.error.description);
		} else if (res.status === 200 && res.data) {
			saveBlob(res.data, 'trees.geojson');
		}
	};

	public subscribe = () => {
		menuBus.on('showMap', this.handleShow);
		mapBus.on('bounds', this.handleBounds);

		return () => {
			menuBus.off('showMap', this.handleShow);
			mapBus.off('bounds', this.handleBounds);
		};
	};
}
