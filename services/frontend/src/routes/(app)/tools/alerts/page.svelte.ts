import { getAlertList, type IAlertRecord } from '$lib/api/alerts';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IError, IUserRead } from '$lib/types';
import { formatDate, shortenDisplayName } from '$lib/utils/strings';
import { onPageFocus } from '$lib/utils/onPageFocus';

export class PageState {
	alerts = $state<IAlertRecord[]>([]);
	query = $state<string>('');
	isLoading = $state<boolean>(false);
	error = $state<IError | undefined>(undefined);

	filteredAlerts = $derived.by(() => {
		const q = this.query.trim().toLowerCase();

		if (!q) {
			return this.alerts;
		}

		return this.alerts.filter((alert) => {
			const reporter = this.reporter(alert);
			const reporterName =
				reporter?.name ??
				(alert.source === 'telegram' && alert.username ? `@${alert.username}` : '');

			const shortReporterName = shortenDisplayName(reporterName);

			return (
				formatDate(alert.created_at).toLowerCase().includes(q) ||
				reporterName.toLowerCase().includes(q) ||
				shortReporterName.toLowerCase().includes(q) ||
				(alert.description ?? '').toLowerCase().includes(q)
			);
		});
	});

	reload = async (options?: { silent?: boolean }) => {
		if (!options?.silent) {
			this.isLoading = true;
		}
		this.error = undefined;
		const res = await getAlertList();
		if (!options?.silent) {
			this.isLoading = false;
		}
		if (res.status === 200 && res.data) {
			this.alerts = res.data.alerts;
			userStore.add(res.data.users ?? []);
		} else {
			this.error = res.error ?? {
				code: 'load_failed',
				description: `HTTP ${res.status}`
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
			if (!this.isLoading) {
				this.reload({ silent: true });
			}
		});
	};
}
