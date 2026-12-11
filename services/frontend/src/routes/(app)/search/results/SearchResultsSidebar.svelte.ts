import { getSearchTreesCSV, searchTrees } from '$lib/api/trees';
import { mapBus } from '$lib/buses/mapBus';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { combineQuery, missingQuery } from '$lib/stores/mapLayerStore';
import { mapMode } from '$lib/stores/mapMode';
import { mapStore } from '$lib/stores/mapStore';
import { searchStore } from '$lib/stores/searchStore';
import { treeStore } from '$lib/stores/treeStore.svelte';
import type { IBounds, ITree } from '$lib/types';
import { get } from 'svelte/store';

export class SearchResultsSidebarLogic {
	treeIds = $state<string[]>([]);
	trees = $derived(
		this.treeIds
			.map((id) => treeStore.get(id))
			.filter((t): t is ITree => Boolean(t && t.state !== 'placeholder' && t.state !== 'gone'))
	);
	selectedTreeId = $state<string | null>(null);
	loading = $state<boolean>(false);
	error = $state<string | null>(null);
	query = $state<string>('');
	bounds: IBounds | undefined = undefined;
	zoom = $state<number | undefined>(undefined);

	getDownloadUrl = () => {
		return getSearchTreesCSV(
			combineQuery(this.query, get(missingQuery)) ?? '',
			this.zoom ?? get(mapStore).zoom,
			this.bounds
		);
	};

	selectTree = (tree: ITree) => {
		this.selectedTreeId = tree.id;
		const ll = { lat: tree.lat, lng: tree.lon };
		mapBus.emit('pin', ll);
	};

	navigateToPreview = async (e: Event, treeId: string) => {
		e.preventDefault();
		e.stopPropagation();
		await goto(routes.treeDetails(treeId));
	};

	reload = async (query: string, zoom?: number, bounds?: IBounds) => {
		if (query !== this.query) {
			this.bounds = undefined;
			this.zoom = undefined;
		}
		if (bounds) {
			this.bounds = bounds;
		}
		if (zoom !== undefined) {
			this.zoom = zoom;
		}
		this.query = query;
		this.error = null;

		const effective = combineQuery(query, get(missingQuery));

		if (!effective) {
			this.treeIds = [];
			this.selectedTreeId = null;
			this.loading = false;
			searchStore.set(undefined);
			mapBus.emit('pin', undefined);
			return;
		}

		searchStore.set(query);
		this.loading = true;

		try {
			const res = await searchTrees(effective, this.zoom ?? get(mapStore).zoom, this.bounds);
			if (res.status === 200 && res.data) {
				treeStore.add(res.data.trees);
				this.treeIds = res.data.trees
					.filter((t) => t.state !== 'placeholder' && t.state !== 'gone')
					.map((t) => t.id);
				if (this.selectedTreeId && !this.treeIds.includes(this.selectedTreeId)) {
					this.selectedTreeId = null;
					mapBus.emit('pin', undefined);
				}
			} else {
				this.treeIds = [];
				this.selectedTreeId = null;
				mapBus.emit('pin', undefined);
				if (res.error) {
					this.error = res.error.description;
					showError(res.error.description);
				}
			}
		} catch (err) {
			this.treeIds = [];
			this.selectedTreeId = null;
			mapBus.emit('pin', undefined);
			const message = err instanceof Error ? err.message : 'Failed to search trees';
			this.error = message;
			showError(message);
		} finally {
			this.loading = false;
		}
	};

	handleClose = async () => {
		this.selectedTreeId = null;
		searchStore.set(undefined);
		mapBus.emit('pin', undefined);
		await goto(routes.home());
	};

	handleBounds = (bounds: IBounds) => {
		this.bounds = bounds;
		this.zoom = bounds.zoom;
		if (this.query.trim() || get(missingQuery)) {
			void this.reload(this.query, bounds.zoom, bounds);
		}
	};

	init = () => {
		this.selectedTreeId = null;
		this.bounds = undefined;
		this.zoom = undefined;
		mapMode.set('search');
		mapBus.on('bounds', this.handleBounds);

		let previousMissing = get(missingQuery);
		const unsubMissing = missingQuery.subscribe((value) => {
			if (value === previousMissing) {
				return;
			}
			previousMissing = value;
			if (this.query.trim() || value) {
				void this.reload(this.query, this.zoom, this.bounds);
			}
		});

		return () => {
			mapBus.off('bounds', this.handleBounds);
			unsubMissing();
			this.selectedTreeId = null;
			this.bounds = undefined;
			this.zoom = undefined;
			mapBus.emit('pin', undefined);
			mapMode.set(undefined);
		};
	};
}
