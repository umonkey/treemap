import { getUserHistory } from '$lib/api/users';
import { addUsers } from '$lib/stores/userStore';
import type { IChange, IError } from '$lib/types';

export class UserHistoryPageState {
	loading = $state<boolean>(false);
	error = $state<IError | undefined>(undefined);
	changes = $state<IChange[]>([]);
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
		this.changes = [];
		this.cursor = null;
		this.hasMore = false;
		this.error = undefined;

		await this.loadMore(id);
	};

	public loadMore = async (id: string) => {
		if (this.loading || (this.changes.length > 0 && !this.hasMore)) {
			return;
		}

		this.loading = true;
		this.error = undefined;

		try {
			const res = await getUserHistory(id, this.cursor);
			if (this.#currentId !== id) {
				return;
			}

			if (res.status === 200 && res.data) {
				addUsers(res.data.users);

				const added: IChange[] = [];
				for (const change of res.data.props) {
					if (this.#seenIds.has(change.id)) {
						continue;
					}
					this.#seenIds.add(change.id);
					added.push(change);
				}

				this.changes = [...this.changes, ...added];
				this.cursor = res.data.next_cursor ?? null;
				this.hasMore = Boolean(res.data.next_cursor);
			} else if (res.error) {
				this.error = res.error;
			}
		} catch (err) {
			console.error('Failed to load user history:', err);
		} finally {
			this.loading = false;
		}
	};
}
