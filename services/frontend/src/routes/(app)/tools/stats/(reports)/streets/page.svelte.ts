import { getTopStreets } from '$lib/api/stats';
import type { IError, IStreetStats } from '$lib/types';

export class PageState {
	loading = $state<boolean>(true);
	error = $state<IError | undefined>(undefined);
	stats = $state<IStreetStats[]>([]);

	init = async () => {
		const res = await getTopStreets();

		if (res.status === 200 && res.data) {
			this.stats = res.data.stats;
		} else {
			this.error = res.error;
		}

		this.loading = false;
	};
}
