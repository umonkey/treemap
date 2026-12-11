import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';

export class LayerSelector {
	open = $state<boolean>(false);
	base = $state<string>('light');
	drone = $state<boolean>(false);
	alerts = $state<boolean>(true);
	panoramas = $state<boolean>(false);
	treeHints = $state<boolean>(false);
	water = $state<boolean>(true);
	genus = $state<boolean>(true);
	stickyPoints = $state<boolean>(false);
	center = $state<boolean>(false);

	public init = () => {
		const layers = mapLayerStore.state;
		this.base = layers.base ?? 'light';
		this.drone = layers.drone ?? false;
		this.alerts = layers.alerts ?? true;
		this.panoramas = layers.panoramas ?? false;
		this.treeHints = layers.treeHints ?? false;
		this.water = layers.water ?? true;
		this.genus = layers.genus ?? true;
		this.center = layers.center ?? false;
		this.stickyPoints = (layers.stickyPoints ?? false) && this.center;
	};

	public toggle = () => {
		this.open = !this.open;
	};

	public close = () => {
		this.open = false;
	};

	public handleBackdropClick = (event: MouseEvent) => {
		if (event.target !== event.currentTarget) {
			return;
		}

		this.close();
	};

	public handleBackdropContextMenu = (event: MouseEvent) => {
		if (event.target !== event.currentTarget) {
			return;
		}

		event.preventDefault();
		this.close();
	};

	public setBase = (value: string) => {
		this.base = value;

		mapLayerStore.patch({ base: value });
	};

	public toggleDrone = () => {
		this.drone = !this.drone;

		mapLayerStore.patch({ drone: this.drone });
	};

	public toggleAlerts = () => {
		this.alerts = !this.alerts;

		mapLayerStore.patch({ alerts: this.alerts });
	};

	public togglePanoramas = () => {
		this.panoramas = !this.panoramas;

		mapLayerStore.patch({ panoramas: this.panoramas });
	};

	public toggleTreeHints = () => {
		this.treeHints = !this.treeHints;

		mapLayerStore.patch({ treeHints: this.treeHints });
	};

	public toggleWater = () => {
		this.water = !this.water;

		mapLayerStore.patch({ water: this.water });
	};

	public toggleGenus = () => {
		this.genus = !this.genus;

		mapLayerStore.patch({ genus: this.genus });
	};

	public toggleStickyPoints = () => {
		if (!this.center) {
			return;
		}

		this.stickyPoints = !this.stickyPoints;

		mapLayerStore.patch({ stickyPoints: this.stickyPoints });
	};

	public toggleCenter = () => {
		this.center = !this.center;

		if (!this.center) {
			this.stickyPoints = false;
		}

		mapLayerStore.patch({
			center: this.center,
			...(this.center ? {} : { stickyPoints: false })
		});
	};
}
