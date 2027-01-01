import { getObservations } from '$lib/api/observations';
import { getTree } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { treeStore } from '$lib/stores/treeStore.svelte';
import type { IError, IObservation, ISingleTree } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';

export const TREE_CONTEXT_KEY = Symbol('tree-layout');

export class TreeLayoutState {
	id = $state<string>();

	// The single-tree payload, kept for fields the map cache doesn't carry
	// (e.g. comment_count / users).
	response = $state<ISingleTree>();

	/** Cache is the source of truth; single-tree-only fields survive the merge. */
	tree = $derived.by<ISingleTree | undefined>(() => {
		const cached = this.id ? treeStore.get(this.id) : undefined;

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

	public reload = (id: string, options?: { silent?: boolean }) => {
		const silent = options?.silent ?? false;

		this.id = id;
		if (!silent) {
			this.response = undefined;
			this.error = undefined;
			this.statusCode = undefined;
			this.observations = null;
			this.loading = true;
		}

		getTree(id).then((res) => {
			if (this.id !== id) {
				return;
			}

			if (res.status === 200 && res.data) {
				this.statusCode = res.status;
				this.response = res.data;
				this.error = undefined;

				const ll = { lat: res.data.lat, lng: res.data.lon };
				mapBus.emit('pin', ll);
				if (!silent) {
					mapBus.emit('move', ll);
				}
			} else if (!silent) {
				this.statusCode = res.status;
				this.response = undefined;
				this.error = res.error;
				if (res.status !== 404 && res.error) {
					showError(res.error.description);
				}
			}

			if (!silent) {
				this.loading = false;
			}
		});

		getObservations(id).then((res) => {
			if (this.id !== id) {
				return;
			}
			if (res.status === 200 && res.data) {
				this.observations = res.data;
			} else if (!silent) {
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

	public handleClose = async (pathname?: string) => {
		if (!this.id) {
			await goto(routes.home());
			return;
		}

		const id = this.id;
		const editingPaths = [
			routes.treeEdit(id),
			routes.treeEditSpecies(id),
			routes.treeHeight(id),
			routes.treeDiameter(id),
			routes.treeCircumference(id),
			routes.treeDead(id),
			routes.treeDelete(id),
			routes.treeReplace(id),
			routes.treeMove(id)
		];

		if (pathname && editingPaths.includes(pathname)) {
			await goto(routes.treeDetails(id));
			return;
		}

		await goto(routes.home());
	};

	/** Register page-focus reload and clear the map pin on unmount. */
	public init = () => {
		const cleanupFocus = onPageFocus(() => {
			if (this.id && !this.loading) {
				this.reload(this.id, { silent: true });
			}
		});

		return () => {
			cleanupFocus();
			mapBus.emit('pin', undefined);
		};
	};
}
