import { mapState } from './MapLibre.svelte.ts';
import { LayerSelector } from './LayerSelector.svelte.ts';

export class MapControlsLogic {
	layers = new LayerSelector();
	rotation = $state(0);

	public zoomIn = () => {
		mapState.map?.zoomIn();
	};

	public zoomOut = () => {
		mapState.map?.zoomOut();
	};

	public resetNorth = () => {
		mapState.map?.resetNorthPitch();
	};

	public syncRotation = () => {
		const map = mapState.map;
		if (!map) {
			return;
		}

		const update = () => {
			this.rotation = map.getBearing();
		};

		update();
		map.on('rotate', update);
		return () => {
			map.off('rotate', update);
		};
	};
}
