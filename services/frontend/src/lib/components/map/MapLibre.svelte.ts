import { mapBus } from '$lib/buses/mapBus';
import { config } from '$lib/env';
import { locale } from '$lib/locale';
import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
import { mapStore } from '$lib/stores/mapStore.svelte';
import { settingsState } from '$lib/stores/settings.svelte';
import { themeStore } from '$lib/stores/themeStore.svelte';
import type { ILatLng } from '$lib/types';
import { Debouncer } from '$lib/utils/debounce';
import { type LngLatBounds, type Map, type StyleSpecification } from 'maplibre-gl';
import { MapBouncer } from './MapBouncer';
import { isNonActionableMapError } from './mapErrors';

const BASIC_LAYER = `https://api.maptiler.com/maps/openstreetmap/style.json?key=${config.mapTilerKey}&language=${locale.lang}`;
const BASIC_DARK_LAYER = `https://api.maptiler.com/maps/openstreetmap-dark/style.json?key=${config.mapTilerKey}&language=${locale.lang}`;
const LIGHT_LAYER = `https://api.maptiler.com/maps/base-v4-light/style.json?key=${config.mapTilerKey}&language=${locale.lang}`;
const LIGHT_DARK_LAYER = `https://api.maptiler.com/maps/base-v4-dark/style.json?key=${config.mapTilerKey}&language=${locale.lang}`;
const DRONE_LAYER = 'https://treemap-tiles.fra1.cdn.digitaloceanspaces.com/{z}/{x}/{y}.png';

const GOOGLE_LAYER: StyleSpecification = {
	version: 8,
	glyphs: `https://api.maptiler.com/fonts/{fontstack}/{range}.pbf?key=${config.mapTilerKey}`,
	sources: {
		'google-satellite': {
			type: 'raster',
			tiles: ['https://mt1.google.com/vt/lyrs=y&x={x}&y={y}&z={z}'],
			tileSize: 256,
			attribution: '© Google'
		}
	},
	layers: [{ id: 'google-satellite', type: 'raster', source: 'google-satellite' }]
};

export const resolveBaseLayer = (
	base: string | undefined,
	isDark: boolean
): string | StyleSpecification => {
	if (base === 'basic') {
		return isDark ? BASIC_DARK_LAYER : BASIC_LAYER;
	}

	if (base === 'google') {
		return GOOGLE_LAYER;
	}

	return isDark ? LIGHT_DARK_LAYER : LIGHT_LAYER;
};

class MapLibre {
	map = $state.raw<Map>();
	layer = $state<string | StyleSpecification>(
		resolveBaseLayer(mapLayerStore.base, themeStore.isDark)
	);
	droneLayer = $state<string | undefined>(undefined);
	panoramasLayer = $state<boolean>(false);
	treeHintsLayer = $state<boolean>(false);

	zoom = $state<number>(13);
	bearing = $state<number>(0);
	center = $state<ILatLng>(settingsState.center);
	bounds = $state<LngLatBounds>();
	bottomPadding = $state<number>(0);

	private paddingOwner: symbol | null = null;
	private paddingDeferred = false;
	private loaded = false;

	mapBouncer = new MapBouncer();

	onMove: (ll: ILatLng) => void = () => {};

	storeDebouncer = new Debouncer(500);

	public constructor() {
		this.zoom = mapStore.zoom ?? 13;
		this.bearing = mapStore.bearing ?? 0;
		this.center = mapStore.center ?? settingsState.center;

		console.debug(`Read map center from mapStore: ${this.center.lat},${this.center.lng}`);
	}

	public handleLoad = () => {
		if (this.map) {
			this.loaded = true;
			this.bounds = this.map.getBounds();
			this.applyPadding();
			console.debug('MapLibre load fired.');
			this.handleMoveEnd();
		}
	};

	public handleError = (event: { error?: unknown }) => {
		// MapLibre logs its own error to the console when nothing handles it, and
		// the console integration forwards console errors to Sentry. Filter the
		// expected network noise here so it never becomes an issue.
		if (isNonActionableMapError(event)) {
			console.debug('[map] Ignoring non-actionable error:', event.error);
			return;
		}

		console.error('[map]', event.error);
	};

	public setBottomPadding = (px: number, owner: symbol) => {
		const value = Math.max(0, Math.round(px));
		if (this.paddingOwner === owner && this.bottomPadding === value) {
			return;
		}
		this.paddingOwner = owner;
		this.bottomPadding = value;
		this.applyPadding();
	};

	public clearBottomPadding = (owner: symbol) => {
		if (this.paddingOwner !== owner) return;
		this.paddingOwner = null;
		this.bottomPadding = 0;
		this.applyPadding();
	};

	private applyPadding = () => {
		const map = this.map;

		if (!map) {
			return;
		}

		// setPadding() is implemented via jumpTo(), which calls map.stop() and
		// cancels any in-flight easeTo. Defer the padding change until the
		// camera settles so it never interrupts a programmatic move.
		if (map.isMoving()) {
			if (!this.paddingDeferred) {
				this.paddingDeferred = true;

				map.once('moveend', () => {
					this.paddingDeferred = false;
					this.applyPadding();
				});
			}
			return;
		}

		console.debug(`[map] Set bottom padding to ${this.bottomPadding}`);

		map.setPadding({ bottom: this.bottomPadding });
	};

	private updateStore = (bounds?: LngLatBounds) => {
		this.storeDebouncer.run(() => {
			mapStore.update((s) => {
				const newState = { ...s, zoom: this.zoom, bearing: this.bearing };

				if (bounds) {
					const center = this.map?.getCenter();
					if (center) {
						newState.center = { lat: center.lat, lng: center.lng };
					}
				}

				return newState;
			});
		});
	};

	public handleZoom = () => {
		this.updateStore();
	};

	public handleRotate = () => {
		this.updateStore();
	};

	public handleMoveEnd = () => {
		if (!this.loaded || !this.bounds) {
			console.debug('Map not ready, ignoring MapLibre move.');
			return;
		}

		if (!this.mapBouncer.changed(this.bounds)) {
			return;
		}

		this.updateStore(this.bounds);

		mapBus.emit('center', this.center);

		mapBus.emit('bounds', {
			n: this.bounds.getNorth(),
			e: this.bounds.getEast(),
			s: this.bounds.getSouth(),
			w: this.bounds.getWest(),
			zoom: this.zoom
		});

		if (this.onMove) {
			this.onMove(this.center);
		}
	};

	public onMount = () => {
		const cleanupEffect = $effect.root(() => {
			$effect(() => {
				this.updateLayers();
			});
		});

		console.debug(`MapLibre initialized with center in ${this.center.lat},${this.center.lng}`);

		this.updateLayers();

		return () => {
			cleanupEffect();
			this.loaded = false;
		};
	};

	private updateLayers = () => {
		console.debug('Updating layers...');

		this.layer = resolveBaseLayer(mapLayerStore.base, themeStore.isDark);

		if (mapLayerStore.drone) {
			this.droneLayer = DRONE_LAYER;
		} else {
			this.droneLayer = undefined;
		}

		this.panoramasLayer = mapLayerStore.panoramas === true;
		this.treeHintsLayer = mapLayerStore.treeHints === true;
	};
}

export const mapState = new MapLibre();
