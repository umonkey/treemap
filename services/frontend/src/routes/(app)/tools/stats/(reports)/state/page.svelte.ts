import { getStateStats } from '$lib/api/stats';
import type { IError, IStateStats } from '$lib/types';

export class PageState {
	loading = $state<boolean>(true);
	error = $state<IError | undefined>(undefined);
	stats = $state<IStateStats[]>([]);

	init = async () => {
		const res = await getStateStats();

		if (res.status === 200 && res.data) {
			this.stats = res.data.stats;
		} else {
			this.error = res.error;
		}

		this.loading = false;
	};
}
