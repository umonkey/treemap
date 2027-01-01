import { getSpeciesStats } from '$lib/api/stats';
import type { IError, ISpeciesStats } from '$lib/types';

export class PageState {
	loading = $state<boolean>(true);
	error = $state<IError | undefined>(undefined);
	stats = $state<ISpeciesStats[]>([]);

	init = async () => {
		const res = await getSpeciesStats();

		if (res.status === 200 && res.data) {
			this.stats = res.data.stats;
		} else {
			this.error = res.error;
		}

		this.loading = false;
	};
}
