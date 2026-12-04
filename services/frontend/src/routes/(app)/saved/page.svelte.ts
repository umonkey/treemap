import { getLikedTrees } from '$lib/api/trees';
import { routes } from '$lib/routes';
import { addTrees } from '$lib/stores/treeStore';
import { addUsers } from '$lib/stores/userStore';
import type { ITree } from '$lib/types';
import { formatDate } from '$lib/utils/strings';
import { formatSpecies } from '$lib/utils/trees';

const PAGE_SIZE = 24;

export type Tile = {
	id: string;
	link: string;
	species: string;
	address: string | null;
	image: string | null;
	updated_at: string;
};

const formatTile = (tree: ITree): Tile => {
	return {
		id: tree.id,
		link: routes.treeDetails(tree.id),
		species: formatSpecies(tree.species),
		address: tree.address,
		image: tree.thumbnail_url ?? null,
		updated_at: formatDate(tree.added_at)
	};
};

export class PageState {
	tiles = $state<Tile[]>([]);
	loading = $state<boolean>(false);
	error = $state<boolean>(false);
	cursor = $state<string | null>(null);
	hasMore = $state<boolean>(true);
	statusCode = $state<number>(200);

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
			const { status, data } = await getLikedTrees(params);
			this.statusCode = status;

			if (status < 400 && data) {
				addTrees(data.trees);
				addUsers(data.users);

				const added = data.trees.map(formatTile);
				this.tiles = [...this.tiles, ...added];
				this.error = false;
				this.cursor = data.next_cursor ?? null;
				this.hasMore = Boolean(data.next_cursor);
			} else {
				this.error = true;
			}
		} catch (err) {
			console.error('Failed to load saved trees:', err);
			this.error = true;
		} finally {
			this.loading = false;
		}
	};

	reset = () => {
		this.cursor = null;
		this.tiles = [];
		this.hasMore = true;
		this.statusCode = 200;
	};

	handleLoadMore = () => {
		if (this.loading || !this.hasMore) {
			return;
		}

		this.load();
	};
}
