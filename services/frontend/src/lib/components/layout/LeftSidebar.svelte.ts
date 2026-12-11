import { signInWithGoogle } from '$lib/auth';
import { mobileSidebarStore } from '$lib/stores/mobileSidebarStore.svelte';
import { pwaStore } from '$lib/stores/pwaStore.svelte';

class ComponentState {
	public close = () => {
		mobileSidebarStore.set(false);
	};

	public install = () => {
		const event = pwaStore.event;
		if (event) {
			event.prompt();
			this.close();
		}
	};

	public signIn = () => {
		this.close();
		signInWithGoogle();
	};

	public handleOverlayClick = (e: MouseEvent) => {
		if (e.target === e.currentTarget) {
			this.close();
		}
	};

	public static componentState = new ComponentState();
}

export const componentState = ComponentState.componentState;
