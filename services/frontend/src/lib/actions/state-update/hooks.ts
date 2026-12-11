// Loads data required by a state update form, performs updates.

import { getTree, updateTreeState } from '$lib/api/trees';
import { goto, routes } from '$lib/routes';
import { treeStore } from '$lib/stores/treeStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { ITree } from '$lib/types';
import { writable } from 'svelte/store';

export const stateUpdater = (tree_id: string, state: string) => {
	const loading = writable<boolean>(true);
	const error = writable<string | undefined>(undefined);
	const busy = writable<boolean>(false);
	const tree = writable<ITree | undefined>(undefined);

	const reload = async (tree_id: string) => {
		console.debug(`[height editor] Reloading tree ${tree_id}`);

		loading.set(true);
		error.set(undefined);

		const p1 = getTree(tree_id).then((res) => {
			if (res.status === 200 && res.data) {
				tree.set(res.data);
				treeStore.add([res.data]);
				userStore.add(res.data.users);
			} else if (res.error) {
				error.set(res.error.description);
			}
		});

		await Promise.all([p1]).finally(() => {
			loading.set(false);
		});
	};

	const save = async () => {
		busy.set(true);

		await updateTreeState(tree_id, state)
			.then((res) => {
				if (res.status === 200 && res.data) {
					treeStore.add([res.data]);
					goto(routes.treePhotos(tree_id));
				} else if (res.error) {
					error.set(res.error.description);
				}
			})
			.finally(() => {
				busy.set(false);
			});
	};

	const close = (e?: Event) => {
		e?.preventDefault();
		goto(routes.treeDetails(tree_id));
	};

	reload(tree_id);

	return {
		loading,
		busy,
		error,
		tree,
		reload,
		save,
		close
	};
};
