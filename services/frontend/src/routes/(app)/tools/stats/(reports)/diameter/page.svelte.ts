import { getTopDiameter } from '$lib/api/stats';
import type { IError, ITree } from '$lib/types';

export class PageState {
	loading = $state<boolean>(true);
	error = $state<IError | undefined>(undefined);
	trees = $state<ITree[]>([]);

	init = async () => {
		const res = await getTopDiameter();

		if (res.status === 200 && res.data) {
			this.trees = res.data.trees;
		} else {
			this.error = res.error;
		}

		this.loading = false;
	};
}
