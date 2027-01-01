import { signInWithGoogle } from '$lib/auth';
import { pwaStore } from '$lib/stores/pwaStore.svelte';

export class MenuPopoverLogic {
	view = $state<'main' | 'tools'>('main');

	public reset = () => {
		this.view = 'main';
	};

	public showTools = () => {
		this.view = 'tools';
	};

	public showMain = () => {
		this.view = 'main';
	};

	public install = (close: () => void) => {
		const event = pwaStore.event;
		if (event) {
			event.prompt();
			close();
		}
	};

	public signIn = (close: () => void) => {
		close();
		signInWithGoogle();
	};
}
