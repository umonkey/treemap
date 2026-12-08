import { updateWater } from '$lib/api/water';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import type { IWaterSource } from '$lib/types';

export class PageState {
	status = $state<string>('operational');
	saving = $state<boolean>(false);
	error = $state<string | undefined>(undefined);
	currentId = $state<string>('');

	init = (source: IWaterSource) => {
		if (this.currentId === source.id) {
			return;
		}

		this.currentId = source.id;
		this.status = source.status;
	};

	handleStatusChange = (value: string) => {
		this.status = value;
	};

	handleConfirm = async (id: string, onUpdated: (source: IWaterSource) => void) => {
		this.saving = true;
		this.error = undefined;

		try {
			const res = await updateWater(id, { status: this.status });

			if (res.status >= 200 && res.status < 400 && res.data) {
				onUpdated(res.data);
				await goto(routes.waterDetails(id));
			} else {
				this.error = res.error?.description ?? `Error ${res.status} updating water source.`;
				showError(this.error);
			}
		} finally {
			this.saving = false;
		}
	};

	handleCancel = async (id: string) => {
		await goto(routes.waterDetails(id));
	};
}
