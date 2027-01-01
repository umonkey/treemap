import { mapBus } from '$lib/buses/mapBus';
import { routes } from '$lib/routes';
import type { IBounds } from '$lib/types';

export class ToolsPopoverLogic {
	open = $state(false);
	downloadOpen = $state(false);
	bounds = $state<IBounds | undefined>(undefined);

	public toggle = () => {
		this.open = !this.open;
	};

	public close = () => {
		this.open = false;
	};

	public openDownload = () => {
		this.open = false;
		this.downloadOpen = true;
	};

	public closeDownload = () => {
		this.downloadOpen = false;
	};

	private handleBounds = (bounds: IBounds) => {
		this.bounds = bounds;
	};

	public subscribe = () => {
		mapBus.on('bounds', this.handleBounds);

		return () => {
			mapBus.off('bounds', this.handleBounds);
		};
	};
}

export const toolsPaths = {
	addTree: () => routes.addTree(),
	addRow: () => routes.addRow(),
	addWater: () => routes.addWater(),
	addAlert: () => routes.addAlert()
};
