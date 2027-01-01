import { getUpdatedTrees } from '$lib/api/trees';
import { locale } from '$lib/locale';
import { routes } from '$lib/routes';
import { treeStore } from '$lib/stores/treeStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { ITree } from '$lib/types';
import { formatDate } from '$lib/utils/strings';
import { formatSpecies, shortDetails } from '$lib/utils/trees';

const PAGE_SIZE = 24;

export type Tile = {
	id: string;
	link: string;
	species: string;
	address: string | null;
	image: string | null;
	updated_at: string;
	state: string;
	details: string;
	author: string;
};

const formatTile = (tree: ITree): Tile => {
	const user = tree.added_by ? userStore.get(tree.added_by) : undefined;

	return {
		id: tree.id,
		link: routes.treeDetails(tree.id),
		species: formatSpecies(tree.species),
		address: tree.address,
		image: tree.thumbnail_url ?? null,
		updated_at: formatDate(tree.updated_at),
		state: tree.state,
		details: shortDetails(tree),
		author: user?.name ?? locale.userUnknown()
	};
};

export class PageState {
	treeIds = $state<string[]>([]);
	tiles = $derived(
		this.treeIds
			.map((id) => treeStore.get(id))
			.filter((t): t is ITree => Boolean(t))
			.map(formatTile)
	);
	loading = $state<boolean>(false);
	error = $state<boolean>(false);
	cursor = $state<string | null>(null);
	hasMore = $state<boolean>(true);

	load = async () => {
		if (this.loading || !this.hasMore) {
			return;
		}

		const params = {
			limit: PAGE_SIZE,
			cursor: this.cursor
		};

		try {
			this.loading = true;
			const { status, data } = await getUpdatedTrees(params);

			if (status < 400 && data) {
				treeStore.add(data.trees);
				userStore.add(data.users);

				this.treeIds = [...this.treeIds, ...data.trees.map((t) => t.id)];
				this.error = false;
				this.cursor = data.next_cursor ?? null;
				this.hasMore = Boolean(data.next_cursor);
			} else {
				this.error = true;
			}
		} catch (err) {
			console.error('Failed to load updated trees:', err);
			this.error = true;
		} finally {
			this.loading = false;
		}
	};

	reset = () => {
		this.cursor = null;
		this.treeIds = [];
		this.hasMore = true;
	};

	handleLoadMore = () => {
		if (this.loading || !this.hasMore) {
			return;
		}
		this.load();
	};
}
