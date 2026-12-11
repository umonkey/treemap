export type MapMode = 'move' | 'add' | 'add-row' | 'preview' | 'search' | undefined;

class MapModeStore {
	value = $state<MapMode>(undefined);

	set = (v: MapMode) => {
		this.value = v;
	};
}

export const mapMode = new MapModeStore();
