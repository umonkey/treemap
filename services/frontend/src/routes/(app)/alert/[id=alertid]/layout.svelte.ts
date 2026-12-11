import { getAlert, type IAlert } from '$lib/api/alerts';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { addAlerts, alertStore } from '$lib/stores/alertStore.svelte';
import type { IError } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';

export const ALERT_CONTEXT_KEY = Symbol('alert-layout');

export class AlertLayoutState {
	id = $state<string>();
	response = $state<IAlert>();
	alert = $derived.by<IAlert | undefined>(() => {
		const cached = this.id ? alertStore.get(this.id) : undefined;
		if (!cached && !this.response) return undefined;
		return { ...this.response, ...cached } as IAlert;
	});
	loading = $state(false);
	error = $state<IError>();
	statusCode = $state<number>();

	public init = () => {
		const cleanupFocus = onPageFocus(() => {
			if (this.id && !this.loading) {
				this.reload(this.id, { silent: true });
			}
		});

		return () => {
			cleanupFocus();
			mapBus.emit('pin', undefined);
		};
	};

	public reload = (id: string, options?: { silent?: boolean }) => {
		const silent = options?.silent ?? false;
		this.id = id;
		if (!silent) {
			this.response = undefined;
			this.error = undefined;
			this.statusCode = undefined;
			this.loading = true;
			mapBus.emit('pin', undefined);
		}

		getAlert(id).then((res) => {
			if (this.id !== id) {
				return;
			}

			if (res.status === 200 && res.data) {
				this.statusCode = res.status;
				this.response = res.data;
				addAlerts([res.data]);

				if (!silent && res.data.lat !== null && res.data.lon !== null) {
					const ll = { lat: res.data.lat, lng: res.data.lon };
					mapBus.emit('pin', ll);
					mapBus.emit('move', ll);
				}
			} else if (!silent) {
				this.statusCode = res.status;
				this.response = undefined;
				this.error = res.error;
				if (res.status !== 404 && res.error) {
					showError(res.error.description);
				}
			}

			if (!silent) {
				this.loading = false;
			}
		});
	};

	public applyUpdate = (updated: IAlert) => {
		this.id = updated.id;
		addAlerts([updated]);
	};

	/** Increment the comments badge without remounting the whole panel. */
	public applyCommentAdded = () => {
		if (!this.id) {
			return;
		}

		alertStore.update(this.id, (a) => ({
			...a,
			comment_count: (a.comment_count ?? 0) + 1
		}));

		if (this.response) {
			this.response = {
				...this.response,
				comment_count: (this.response.comment_count ?? 0) + 1
			};
		}
	};

	public handleClose = async (pathname?: string) => {
		if (!this.id) {
			return;
		}

		if (pathname === routes.alertEdit(this.id)) {
			await goto(routes.alertDetails(this.id));
			return;
		}

		mapBus.emit('pin', undefined);
		await goto(routes.map());
	};
}
