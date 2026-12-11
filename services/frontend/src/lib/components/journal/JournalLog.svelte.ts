import { getEntityJournal } from '$lib/api/journal';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IError, IHistoryChange, JournalEntityType } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';

export class JournalLogState {
	loading = $state<boolean>(false);
	error = $state<IError | undefined>(undefined);
	changes = $state<IHistoryChange[]>([]);
	cursor = $state<string | null>(null);
	hasMore = $state<boolean>(false);

	#entityType: JournalEntityType | null = null;
	#entityId: string | null = null;
	#seenIds = new Set<string>();

	public init = () => {
		return onPageFocus(() => {
			if (this.#entityType && this.#entityId && !this.loading) {
				void this.reload(this.#entityType, this.#entityId, { silent: true });
			}
		});
	};

	public reload = async (
		entityType: JournalEntityType,
		entityId: string,
		options?: { silent?: boolean }
	) => {
		const silent = options?.silent ?? false;
		const keyChanged = this.#entityType !== entityType || this.#entityId !== entityId;

		if (!silent && !keyChanged && (this.loading || this.changes.length > 0)) {
			return;
		}

		this.#entityType = entityType;
		this.#entityId = entityId;

		if (!silent) {
			this.#seenIds.clear();
			this.changes = [];
			this.cursor = null;
			this.hasMore = false;
			this.error = undefined;
			await this.loadMore();
			return;
		}

		this.loading = true;
		try {
			const res = await getEntityJournal(entityType, entityId, null);
			if (this.#entityType !== entityType || this.#entityId !== entityId) {
				return;
			}

			if (res.status === 200 && res.data) {
				userStore.add(res.data.users);
				const fresh: IHistoryChange[] = [];
				const freshIds = new Set<string>();

				for (const change of res.data.props) {
					if (freshIds.has(change.id)) {
						continue;
					}
					freshIds.add(change.id);
					fresh.push(change);
				}

				const existing = this.changes.filter((c) => !freshIds.has(c.id));
				this.changes = [...fresh, ...existing];
				for (const id of freshIds) {
					this.#seenIds.add(id);
				}

				if (existing.length === 0) {
					this.cursor = res.data.next_cursor ?? null;
					this.hasMore = Boolean(res.data.next_cursor);
				}
				this.error = undefined;
			} else if (res.error && this.changes.length === 0) {
				this.error = res.error;
			}
		} catch (err) {
			console.error('Failed to refresh journal:', err);
		} finally {
			this.loading = false;
		}
	};

	public loadMore = async () => {
		if (!this.#entityType || !this.#entityId) {
			return;
		}

		if (this.loading || (this.changes.length > 0 && !this.hasMore)) {
			return;
		}

		const entityType = this.#entityType;
		const entityId = this.#entityId;

		this.loading = true;
		this.error = undefined;

		try {
			const res = await getEntityJournal(entityType, entityId, this.cursor);
			if (this.#entityType !== entityType || this.#entityId !== entityId) {
				return;
			}

			if (res.status === 200 && res.data) {
				userStore.add(res.data.users);
				const added: IHistoryChange[] = [];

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
			console.error('Failed to load journal:', err);
		} finally {
			this.loading = false;
		}
	};
}
