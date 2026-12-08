import { getWater } from '$lib/api/water';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { addUsers } from '$lib/stores/userStore';
import type { IError, IWaterSource } from '$lib/types';

export const WATER_CONTEXT_KEY = Symbol('water-layout');

export class WaterLayoutState {
	id = $state<string>();
	source = $state<IWaterSource>();
	loading = $state(false);
	error = $state<IError>();
	statusCode = $state<number>();

	public reload = (id: string) => {
		this.id = id;
		this.source = undefined;
		this.error = undefined;
		this.statusCode = undefined;
		this.loading = true;

		getWater(id).then((res) => {
			if (this.id !== id) {
				return;
			}

			this.statusCode = res.status;

			if (res.status === 200 && res.data) {
				this.source = res.data;
				addUsers(res.data.users ?? []);

				mapBus.emit('move', { lat: res.data.lat, lng: res.data.lon });
			} else {
				this.source = undefined;
				this.error = res.error;
				if (res.status !== 404 && res.error) {
					showError(res.error.description);
				}
			}
			this.loading = false;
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

	public handleClose = async (isRoot: boolean) => {
		if (!this.id) {
			return;
		}

		await goto(isRoot ? routes.map() : routes.waterDetails(this.id));
	};
}
