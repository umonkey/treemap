import { mobileSidebarStore } from '$lib/stores/mobileSidebarStore.svelte';

export class ToolsSidebarLogic {
	public close = () => {
		mobileSidebarStore.set(false);
	};

	public handleOverlayClick = (e: MouseEvent) => {
		if (e.target === e.currentTarget) {
			this.close();
		}
	};
}
