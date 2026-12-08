import { getWater } from '$lib/api/water';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { routes, goto } from '$lib/routes';
import { addUsers } from '$lib/stores/userStore';
import type { IError, IWaterSource } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';

export const WATER_CONTEXT_KEY = Symbol('water-layout');

export class WaterLayoutState {
	id = $state<string>();
	source = $state<IWaterSource>();
	loading = $state(false);
	error = $state<IError>();
	statusCode = $state<number>();

	public init = () => {
		return onPageFocus(() => {
			if (this.id && !this.loading) {
				this.reload(this.id, { silent: true });
			}
		});
	};

	public reload = (id: string, options?: { silent?: boolean }) => {
		const silent = options?.silent ?? false;
		this.id = id;
		if (!silent) {
			this.source = undefined;
			this.error = undefined;
			this.statusCode = undefined;
			this.loading = true;
		}

		getWater(id).then((res) => {
			if (this.id !== id) {
				return;
			}

			if (res.status === 200 && res.data) {
				this.statusCode = res.status;
				this.source = res.data;
				addUsers(res.data.users ?? []);

				if (!silent) {
					mapBus.emit('move', { lat: res.data.lat, lng: res.data.lon });
				}
			} else if (!silent) {
				this.statusCode = res.status;
				this.source = undefined;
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

	/**
	 * Merge an updated payload from an edit or move response. Those endpoints
	 * return a plain water source, so the details-only fields are kept.
	 */
	public applyUpdate = (updated: IWaterSource) => {
		const current = this.source;

		if (!current) {
			this.source = updated;
			return;
		}

		this.source = {
			...updated,
			files: current.files,
			users: current.users,
			comment_count: current.comment_count
		};
	};

	/** Increment the issues badge without remounting the whole panel. */
	public applyCommentAdded = () => {
		if (!this.source) {
			return;
		}

		this.source = {
			...this.source,
			comment_count: (this.source.comment_count ?? 0) + 1
		};
	};

	public handleClose = async (pathname?: string) => {
		if (!this.id) {
			return;
		}

		if (pathname === routes.waterEdit(this.id) || pathname === routes.waterMove(this.id)) {
			await goto(routes.waterDetails(this.id));
			return;
		}

		await goto(routes.map());
	};
}
