import { getTopCircumference } from '$lib/api/stats';
import { treeStore } from '$lib/stores/treeStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IError, ITree } from '$lib/types';

export class PageState {
	loading = $state<boolean>(true);
	ids = $state<string[]>([]);
	trees = $derived(this.ids.map((id) => treeStore.get(id)).filter((t): t is ITree => Boolean(t)));
	error = $state<IError | undefined>(undefined);

	reload = async () => {
		try {
			this.loading = true;

			const { status, data: list, error: err } = await getTopCircumference();

			if (status === 200 && list) {
				treeStore.add(list.trees);
				userStore.add(list.users);

				this.ids = list.trees.map((t) => t.id);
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
