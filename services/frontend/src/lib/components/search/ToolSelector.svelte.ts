import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
import { locale } from './ToolSelector.lang';

export class ToolSelector {
	readonly tools = [
		{ id: 1, label: locale.toolShow() },
		{ id: 2, label: locale.toolHeight() },
		{ id: 3, label: locale.toolDiameter() },
		{ id: 4, label: locale.toolCircumference() },
		{ id: 5, label: locale.toolChecklist() },
		{ id: 6, label: locale.toolCamera() }
	];

	activeTool = $state<number>(1);

	public init = () => {
		const layers = mapLayerStore.state;

		if (layers.missingHeight) this.activeTool = 2;
		else if (layers.missingDiameter) this.activeTool = 3;
		else if (layers.missingCircumference) this.activeTool = 4;
		else if (layers.missingObservations) this.activeTool = 5;
		else if (layers.missingPhotos) this.activeTool = 6;
		else this.activeTool = 1;
	};

	public selectTool = (id: number) => {
		this.activeTool = id;

		mapLayerStore.patch({
			missingHeight: id === 2,
			missingDiameter: id === 3,
			missingCircumference: id === 4,
			missingObservations: id === 5,
			missingPhotos: id === 6
		});
	};
}
