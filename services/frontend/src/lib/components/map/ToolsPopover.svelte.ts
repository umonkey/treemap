import { routes } from '$lib/routes';

export class ToolsPopoverLogic {
	open = $state(false);

	public toggle = () => {
		this.open = !this.open;
	};

	public close = () => {
		this.open = false;
	};
}

export const toolsPaths = {
	addTree: () => routes.addTree(),
	addRow: () => routes.addRow(),
	addWater: () => routes.addWater(),
	addAlert: () => routes.addAlert(),
	data: () => routes.data()
};
