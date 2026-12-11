import { getSpeciesMismatch } from '$lib/api/stats';
import { treeStore } from '$lib/stores/treeStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IError } from '$lib/types';

export class PageState {
	loading = $state<boolean>(true);
	ids = $state<string[]>([]);
	error = $state<IError | undefined>(undefined);

	reload = async () => {
		try {
			this.loading = true;

			const { status, data: stats, error: err } = await getSpeciesMismatch();

			if (status === 200 && stats) {
				treeStore.add(stats.trees);
				userStore.add(stats.users);

				this.ids = stats.trees.map((t) => t.id);
				this.error = undefined;
			} else {
				this.ids = [];
				this.error = err;
			}
		} finally {
			this.loading = false;
		}
	};
}
