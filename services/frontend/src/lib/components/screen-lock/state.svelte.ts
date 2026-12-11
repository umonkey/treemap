import { settingsStore } from '$lib/stores/settingsStore.svelte';
import { releaseWakeLock, requestWakeLock } from './utils';

class WakeLockState {
	get enabled() {
		return settingsStore.keepAwake;
	}

	set enabled(value: boolean) {
		settingsStore.setKeepAwake(value);
	}

	async update() {
		if (this.enabled) {
			await requestWakeLock();
		} else {
			await releaseWakeLock();
		}
	}

	async handleVisibilityChange() {
		if (this.enabled && typeof document !== 'undefined' && document.visibilityState === 'visible') {
			await requestWakeLock();
		}
	}
}

export const wakeLockState = new WakeLockState();
