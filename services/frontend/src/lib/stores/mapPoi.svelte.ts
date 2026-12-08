import type { ILatLng } from '$lib/types';
import { getDistance } from '$lib/utils/geo';

export interface IMapPoi {
	lat: number;
	lon: number;
	url: string;
}

export interface INearestPoi {
	poi: IMapPoi;
	distance: number;
}

class MapPoiStore {
	trees = $state.raw<IMapPoi[]>([]);
	alerts = $state.raw<IMapPoi[]>([]);
	panoramas = $state.raw<IMapPoi[]>([]);
	water = $state.raw<IMapPoi[]>([]);

	/**
	 * Relative suffix of the tree tab open in the sidebar, e.g. '/photos'.
	 * Empty when no tree tab is open. Written only by the tree layout.
	 */
	treeTab = $state<string>('');

	/**
	 * Relative suffix of the water tab open in the sidebar, e.g. '/photos'.
	 * Empty when no water tab is open. Written only by the water layout.
	 */
	waterTab = $state<string>('');

	/**
	 * Relative suffix of the alert tab open in the sidebar, e.g. '/photos'.
	 * Empty when no alert tab is open. Written only by the alert layout.
	 */
	alertTab = $state<string>('');

	pois = $derived.by(() => {
		const trees = this.treeTab
			? this.trees.map((poi) => ({ ...poi, url: poi.url + this.treeTab }))
			: this.trees;

		const water = this.waterTab
			? this.water.map((poi) => ({ ...poi, url: poi.url + this.waterTab }))
			: this.water;

		const alerts = this.alertTab
			? this.alerts.map((poi) => ({ ...poi, url: poi.url + this.alertTab }))
			: this.alerts;

		return [...trees, ...alerts, ...this.panoramas, ...water];
	});

	getNearest = (center: ILatLng, maxDistance?: number) => {
		const pois = this.pois;
		if (!pois.length) {
			return undefined;
		}

		let minDistance = Infinity;
		let nearestPoi = null;

		for (const poi of pois) {
			const dist = getDistance(center, { lat: poi.lat, lng: poi.lon });
			if (dist < minDistance) {
				minDistance = dist;
				nearestPoi = poi;
			}
		}

		if (!nearestPoi || (maxDistance !== undefined && minDistance > maxDistance)) {
			return undefined;
		}

		return {
			poi: nearestPoi,
			distance: minDistance
		};
	};

	getNearestTrees = (center: ILatLng, count: number, maxDistance?: number): INearestPoi[] => {
		if (count <= 0) {
			return [];
		}
		const list: INearestPoi[] = [];
		for (const poi of this.trees) {
			const distance = getDistance(center, { lat: poi.lat, lng: poi.lon });
			if (maxDistance !== undefined && distance > maxDistance) {
				continue;
			}
			list.push({ poi, distance });
		}
		list.sort((a, b) => a.distance - b.distance);
		return list.slice(0, count);
	};
}

export const mapPoiStore = new MapPoiStore();
