export interface BeforeInstallPromptEvent extends Event {
	readonly platforms: string[];
	readonly userChoice: Promise<{
		outcome: 'accepted' | 'dismissed';
		platform: string;
	}>;
	prompt(): Promise<void>;
}

declare global {
	interface Window {
		deferredPWAEvent?: BeforeInstallPromptEvent;
	}
}

class PwaStore {
	event = $state<BeforeInstallPromptEvent | undefined>(
		typeof window !== 'undefined' ? window.deferredPWAEvent : undefined
	);
	isInstallable = $derived(!!this.event);

	set = (e: BeforeInstallPromptEvent | undefined) => {
		this.event = e;
	};
}

export const pwaStore = new PwaStore();
