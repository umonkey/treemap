import { getRecentComments } from '$lib/api/comments';
import { treeStore } from '$lib/stores/treeStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IComment } from '$lib/types';

export class PageState {
	comments = $state<IComment[]>([]);
	loading = $state<boolean>(true);
	error = $state<boolean>(false);

	load = async () => {
		this.loading = true;
		try {
			const { status, data } = await getRecentComments();

			if (status === 200 && data) {
				userStore.add(data.users);
				treeStore.add(data.trees);
				this.comments = data.comments
					.filter((comment) => comment.entity_type === 'tree')
					.sort((a, b) => b.added_at - a.added_at);
				this.error = false;
			} else {
				this.error = true;
			}
		} catch (err) {
			console.error('Failed to load comments:', err);
			this.error = true;
		} finally {
			this.loading = false;
		}
	};
}
