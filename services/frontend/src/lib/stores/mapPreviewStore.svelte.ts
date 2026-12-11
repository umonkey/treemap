// This store controls the tree preview sidebar on the map.
// It contains the tree id to display, or undefined to hide.
// It is manipulated by the Map component, and used by the MapPreview component.

class MapPreviewStore {
	value = $state<string | undefined>(undefined);

	set = (v: string | undefined) => {
		this.value = v;
	};
}

export const mapPreviewStore = new MapPreviewStore();
