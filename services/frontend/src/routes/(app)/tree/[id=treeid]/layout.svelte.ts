import { getObservations } from '$lib/api/observations';
import { getTree } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { treeStore } from '$lib/stores/treeStore';
import type { IError, IObservation, ISingleTree } from '$lib/types';
import { fromStore } from 'svelte/store';

export const TREE_CONTEXT_KEY = Symbol('tree-layout');

export class TreeLayoutState {
	id = $state<string>();

	// The single-tree payload, kept for fields the map cache doesn't carry
	// (e.g. comment_count / users).
	response = $state<ISingleTree>();

	#trees = fromStore(treeStore);

	/** Cache is the source of truth; single-tree-only fields survive the merge. */
	tree = $derived.by<ISingleTree | undefined>(() => {
		const cached = this.id ? this.#trees.current[this.id] : undefined;

		if (!cached && !this.response) {
			return undefined;
		}

		return { ...this.response, ...cached } as ISingleTree;
	});

	loading = $state(false);
	error = $state<IError>();
	statusCode = $state<number>();
	observations = $state<IObservation | null>(null);
	expand = $state(false);
	query = $state<string>('');

	public reload = (id: string) => {
		this.id = id;
		this.response = undefined;
		this.error = undefined;
		this.statusCode = undefined;
		this.observations = null;
		this.loading = true;

		getTree(id).then((res) => {
			if (this.id !== id) {
				return;
			}

			this.statusCode = res.status;

			if (res.status === 200 && res.data) {
				this.response = res.data;

				const ll = { lat: res.data.lat, lng: res.data.lon };
				mapBus.emit('pin', ll);
				mapBus.emit('move', ll);
			} else {
				this.response = undefined;
				this.error = res.error;
				if (res.status !== 404 && res.error) {
					showError(res.error.description);
				}
			}
			this.loading = false;
		});

		getObservations(id).then((res) => {
			if (this.id !== id) {
				return;
			}
			if (res.status === 200 && res.data) {
				this.observations = res.data;
			} else {
				this.observations = null;
			}
		});
	};

	public toggleExpand = () => {
		this.expand = !this.expand;
	};

	public copyId = async () => {
		if (!this.tree) {
			return;
		}

		try {
			await navigator.clipboard.writeText(this.tree.id);
		} catch (e) {
			console.error('Failed to copy tree id to clipboard', e);
		}
	};

	public handleInput = (value: string) => {
		this.query = value;
	};

	public handleSearch = async (value: string) => {
		await goto(routes.searchQuery(value));
	};

	public handleClose = async (pathname?: string) => {
		if (this.id && pathname === routes.treeEdit(this.id)) {
			await goto(routes.treeDetails(this.id));
			return;
		}
		await goto(routes.home());
	};

	/** Cleanup leaves the map pin behind. */
	public init = () => {
		return () => {
			mapBus.emit('pin', undefined);
		};
	};
}
