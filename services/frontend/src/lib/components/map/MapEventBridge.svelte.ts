import { mapBus } from '$lib/buses/mapBus';
import type { ILatLng } from '$lib/types';
import { LngLatBounds, type Map } from 'maplibre-gl';

export class MapEventBridge {
	private map: Map | undefined;
	private lastTarget: ILatLng | undefined = undefined;

	private handleFit = ({ start, end }: { start: ILatLng; end: ILatLng }) => {
		if (this.map) {
			const bounds = new LngLatBounds();
			console.debug(`[map.events] Fit called.`);
			bounds.extend([start.lng, start.lat]);
			bounds.extend([end.lng, end.lat]);
			this.map.fitBounds(bounds, { padding: 50 });
		}
	};

	private handleMove = (ll: ILatLng) => {
		if (!this.map) {
			console.debug(`[map.events] Move to ${ll.lat},${ll.lng} (unable)`);
			return;
		}

		if (
			this.lastTarget &&
			Math.abs(this.lastTarget.lat - ll.lat) < 1e-5 &&
			Math.abs(this.lastTarget.lng - ll.lng) < 1e-5
		) {
			console.debug(`[map.events] Move ignored (same target) to ${ll.lat},${ll.lng}`);
			return;
		}

		console.debug(`[map.events] Move to ${ll.lat},${ll.lng}`);
		this.lastTarget = ll;
		this.map.easeTo({ center: [ll.lng, ll.lat] });
	};

	public init = (map: Map) => {
		console.debug('[map.events] Init.');

		this.map = map;
		mapBus.on('fit', this.handleFit);
		mapBus.on('move', this.handleMove);

		return () => {
			console.debug('[map.events] Destroy.');

			mapBus.off('fit', this.handleFit);
			mapBus.off('move', this.handleMove);
			this.map = undefined;
			this.lastTarget = undefined;
		};
	};
}
