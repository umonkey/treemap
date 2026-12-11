import { showError } from '$lib/errors';
import { locale } from '$lib/locale';
import { settingsState } from '$lib/stores/settings.svelte';
import type { ILoginResponse } from '$lib/types';
import { ls } from '$lib/utils/localStorage';

const STORAGE_KEY = 'auth_state';

/** Read-only permissions mirrored from the backend's `viewer` role. */
const VIEWER_PERMISSIONS = ['tree:read', 'photo:read', 'comment:read'];

class AuthStore {
	value = $state<ILoginResponse | undefined>(ls.read(STORAGE_KEY));
	isAuthenticated = $derived(!!this.value);

	set = (v: ILoginResponse | undefined) => {
		this.value = v;
		if (!ls.write(STORAGE_KEY, v)) {
			showError(locale.toastStorageError());
		}
	};

	update = (fn: (v: ILoginResponse | undefined) => ILoginResponse | undefined) => {
		this.set(fn(this.value));
	};

	hasPermission = (permission: string): boolean => {
		if (!this.value) {
			if (settingsState.isPrivate) return false;
			return VIEWER_PERMISSIONS.includes(permission);
		}
		if (!Array.isArray(this.value.permissions)) return false;
		return this.value.permissions.includes(permission);
	};
}

export const authStore = new AuthStore();
