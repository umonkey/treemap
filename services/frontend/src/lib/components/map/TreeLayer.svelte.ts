import { getGeoJSON } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { menuBus } from '$lib/buses/menuBus';
import { showError } from '$lib/errors';
import { extendBounds } from '$lib/map';
import { goto, routes } from '$lib/routes';
import { combineQuery, mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
import { mapPoiStore } from '$lib/stores/mapPoi.svelte';
import { mapStore } from '$lib/stores/mapStore.svelte';
import { searchStore } from '$lib/stores/searchStore.svelte';
import type { IBounds } from '$lib/types';
import { Debouncer } from '$lib/utils/debounce';

type Properties = {
	id: string;
	state: string;
	type: string;
	crown: number;
	trunk: number;
	genus?: string;
};

type Feature = {
	type: 'Feature';
	id: string;
	// eslint-disable-next-line @typescript-eslint/no-explicit-any
	geometry: any;
	properties: Properties;
};

type Collection = {
	type: 'FeatureCollection';
	features: Feature[];
};

export class TreeLayerLogic {
	bounds = $state<IBounds | undefined>(undefined);
	zoom = $state<number | undefined>(undefined);
	markers = $state.raw<Collection | undefined>(undefined);
	fetchDebouncer = new Debouncer(100);

	public readonly crownRadiusSmall = 4;

	// eslint-disable-next-line @typescript-eslint/no-explicit-any
	public readonly crownRadiusLarge: any = [
		'interpolate',
		['exponential', 2],
		['zoom'],
		10,
		['*', ['get', 'crown'], 0.00428],
		22,
		['*', ['get', 'crown'], 17.534]
	];

	// eslint-disable-next-line @typescript-eslint/no-explicit-any
	public readonly trunkRadiusLarge: any = [
		'interpolate',
		['exponential', 2],
		['zoom'],
		10,
		['*', ['get', 'trunk'], 0.00428],
		22,
		['*', ['get', 'trunk'], 17.534]
	];

	private reload = () => {
		if (!this.bounds) {
			return;
		}

		const search = combineQuery(searchStore.value, mapLayerStore.missingQuery);
		const zoom = this.zoom ?? mapStore.zoom;

		const { n, e, s, w } = extendBounds(this.bounds);

		this.fetchDebouncer.run(() => {
			getGeoJSON(n, e, s, w, search, zoom)
				.then(({ status, data }) => {
					if (!this.bounds) {
						return;
					}
					if (status === 200 && data) {
						const collection = data as unknown as Collection;
						console.debug(`[TreeLayer] Received ${collection.features.length} features.`);
						this.markers = collection;
						mapPoiStore.trees = collection.features.map((f) => ({
							lat: f.geometry.coordinates[1],
							lon: f.geometry.coordinates[0],
							url: routes.treeDetails(f.properties.id)
						}));
					}
				})
				.catch((e) => {
					console.error('Error loading trees.', e);
					showError('Error loading trees, please try again.');
				});
		});
	};

	private handleBounds = (bounds: IBounds) => {
		this.bounds = bounds;
		this.zoom = bounds.zoom;
		this.reload();
	};

	// eslint-disable-next-line @typescript-eslint/no-explicit-any
	public handleClick = async (e: any) => {
		if ((this.zoom ?? mapStore.zoom) < 15) {
			return;
		}

		if (!e.features || e.features.length === 0) {
			return;
		}

		const feature = e.features[0];
		const treeId = feature.properties.id;

		// Move the map immediately.  This makes us not wait until the tree
		// preview loads the data and displays it, but perform an animated move,
		// which makes the UI look more responsive.
		const [lng, lat] = feature.geometry.coordinates;
		mapBus.emit('move', { lat, lng });

		console.debug(`[TreeLayer] Tree ${treeId} clicked.`);

		// Tree POIs in the store already carry the open tab (mapPoiStore.pois), but
		// this handler builds the URL directly, so apply the same suffix here.
		await goto(routes.treeDetails(treeId) + mapPoiStore.treeTab);

		if (navigator.vibrate) {
			navigator.vibrate(50);
		}
	};

	// eslint-disable-next-line @typescript-eslint/no-explicit-any
	public handleContextMenu = (e: any) => {
		if ((this.zoom ?? mapStore.zoom) < 15) {
			return;
		}

		if (!e.features || e.features.length === 0) {
			return;
		}

		const feature = e.features[0];
		const treeId = feature.properties.id;

		console.debug(`[TreeLayer] Tree ${treeId} context menu.`);

		if (navigator.vibrate) {
			navigator.vibrate(50);
		}

		// svelte-maplibre layer callbacks receive a LayerClickInfo wrapper
		// ({ map, event, features, ... }), not the raw MapLibre event.
		const rect = e.map.getContainer().getBoundingClientRect();

		menuBus.emit('show', {
			id: treeId,
			x: rect.left + e.event.point.x,
			y: rect.top + e.event.point.y
		});
	};

	public onMount = () => {
		mapBus.on('bounds', this.handleBounds);
		mapBus.on('reload', this.reload);

		let previousMissing = mapLayerStore.missingQuery;
		const cleanupEffect = $effect.root(() => {
			$effect(() => {
				const value = mapLayerStore.missingQuery;
				if (value !== previousMissing) {
					previousMissing = value;
					this.reload();
				}
			});
		});

		return () => {
			this.bounds = undefined;
			this.zoom = undefined;
			this.markers = undefined;
			mapBus.off('bounds', this.handleBounds);
			mapBus.off('reload', this.reload);
			cleanupEffect();
			mapPoiStore.trees = [];
		};
	};
}

export { TreeLayerLogic as TreeLayerState };
