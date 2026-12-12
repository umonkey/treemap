import { getAlertFull, type IAlertRecord } from '$lib/api/alerts';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IError, IUserRead } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';

export class PageState {
	alert = $state<IAlertRecord | undefined>(undefined);
	isLoading = $state<boolean>(false);
	error = $state<IError | undefined>(undefined);
	currentId: string | undefined = undefined;

	reload = async (id: string, options?: { silent?: boolean }) => {
		if (this.currentId === id && !options?.silent) {
			return;
		}

		this.currentId = id;
		if (!options?.silent) {
			this.isLoading = true;
		}
		this.error = undefined;

		const full = await getAlertFull(id);

		if (!options?.silent) {
			this.isLoading = false;
		}

		if (full.status === 200 && full.data) {
			this.alert = full.data.alert;
			userStore.add(full.data.users ?? []);
		} else {
			this.alert = undefined;
			this.error = full.error ?? {
				code: 'load_failed',
				description: `HTTP ${full.status}`
			};
		}
	};

	reporter = (alert: IAlertRecord): IUserRead | undefined => {
		if (alert.source !== 'web') {
			return undefined;
		}

		return userStore.get(alert.created_by);
	};

	public setup = () => {
		return onPageFocus(() => {
			if (this.currentId && !this.isLoading) {
				this.reload(this.currentId, { silent: true });
			}
		});
	};
}
