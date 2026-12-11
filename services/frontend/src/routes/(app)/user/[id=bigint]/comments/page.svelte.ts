import { getUserComments } from '$lib/api/users';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IComment } from '$lib/types';

export class UserCommentsPageState {
	loading = $state<boolean>(false);
	error = $state<string | null>(null);
	comments = $state<IComment[]>([]);
	cursor = $state<string | null>(null);
	hasMore = $state<boolean>(false);

	#currentId: string | null = null;
	#seenIds = new Set<string>();

	public reload = async (id: string) => {
		if (this.#currentId === id) {
			return;
		}

		this.#currentId = id;
		this.#seenIds.clear();
		this.comments = [];
		this.cursor = null;
		this.hasMore = false;
		this.error = null;

		await this.loadMore(id);
	};

	public loadMore = async (id: string) => {
		if (this.loading || (this.comments.length > 0 && !this.hasMore)) {
			return;
		}

		this.loading = true;
		this.error = null;

		try {
			const res = await getUserComments(id, this.cursor);
			if (this.#currentId !== id) {
				return;
			}

			if (res.status === 200 && res.data) {
				userStore.add(res.data.users);

				const added: IComment[] = [];
				for (const comment of res.data.comments) {
					if (this.#seenIds.has(comment.id)) {
						continue;
					}
					this.#seenIds.add(comment.id);
					added.push(comment);
				}

				this.comments = [...this.comments, ...added];
				this.cursor = res.data.next_cursor ?? null;
				this.hasMore = Boolean(res.data.next_cursor);
			} else if (res.error) {
				this.error = res.error.description;
			}
		} catch (err) {
			console.error('Failed to load user comments:', err);
			this.error = String(err);
		} finally {
			this.loading = false;
		}
	};
}
