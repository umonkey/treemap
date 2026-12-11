<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { hasObservationDefects } from '$lib/utils/observations';
	import { formatSpecies } from '$lib/utils/trees';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { mapPoiStore } from '$lib/stores/mapPoi.svelte';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import QuickEdit from '$lib/components/QuickEdit.svelte';
	import ClipboardUploader from '$lib/components/photos/ClipboardUploader.svelte';
	import TreeTabs from './components/TreeTabs.svelte';
	import { activeTreeTab } from './components/TreeTabs.svelte.ts';
	import { TREE_CONTEXT_KEY, TreeLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const state = new TreeLayoutState();
	setContext(TREE_CONTEXT_KEY, state);

	const id = $derived(page.params.id as string);

	// The POI store appends this to tree URLs so map clicks keep the open tab.
	const tabSuffix = $derived(
		activeTreeTab(page.url.pathname, id, authStore.hasPermission('photo:read'))?.suffix ?? ''
	);

	$effect(() => {
		mapPoiStore.treeTab = tabSuffix;
	});

	// Separate, dependency-free effect: runs cleanup only when the tree sidebar
	// unmounts. Avoids a transient reset on every tab change.
	$effect(() => {
		return () => {
			mapPoiStore.treeTab = '';
		};
	});

	const fullscreenPaths = $derived([
		routes.treeHeight(id),
		routes.treeDiameter(id),
		routes.treeCircumference(id),
		routes.treeEditSpecies(id),
		routes.treeDead(id),
		routes.treeEdit(id)
	]);

	const isFullscreenForm = $derived(fullscreenPaths.includes(page.url.pathname));

	$effect(() => {
		return state.init();
	});

	$effect(() => {
		if (id) state.reload(id);
	});

	const hasDefects = $derived(hasObservationDefects(state.observations));

	const stateBadge = (value: string | null, defects: boolean): string | null => {
		switch (value) {
			case 'alive':
			case 'healthy':
				return defects ? locale.treeStateBadgePoor() : locale.treeStateBadgeFair();
			case 'dead':
				return locale.treeStateBadgeDead();
			case 'stump':
				return locale.treeStateBadgeStump();
			case 'gone':
				return locale.treeStateBadgeGone();
			case 'replaced':
				return locale.treeStateBadgeReplaced();
			default:
				return null;
		}
	};

	const title = $derived(
		state.tree
			? `${formatSpecies(state.tree.species)} — ${state.tree.address ?? 'address unknown'} — ${locale.appTitle()}`
			: `${locale.treeShortTitle()} — ${locale.appTitle()}`
	);
</script>

<svelte:head>
	<title>{title}</title>
</svelte:head>

{#snippet header()}
	{#if state.tree}
		{@const tree = state.tree}
		{@const badge = stateBadge(tree.state, hasDefects)}
		{@const badgeState =
			(tree.state === 'alive' || tree.state === 'healthy') && hasDefects ? 'poor' : tree.state}

		<span class="species">
			<QuickEdit url={routes.treeEditSpecies(id)}>{formatSpecies(tree.species)}</QuickEdit>
		</span>
		{#if badge}
			<span class="state-badge" data-state={badgeState}>{badge}</span>
		{/if}
	{:else if state.error || (state.statusCode !== undefined && state.statusCode !== 200)}
		<span
			>{state.statusCode === 404
				? locale.treeNotFound()
				: (state.error?.description ?? locale.treeNotFound())}</span
		>
	{/if}
{/snippet}

<MapPanel
	onClose={() => state.handleClose(page.url.pathname)}
	nopadding
	fullscreen={isFullscreenForm}
	{header}
>
	<div class="tree-body" class:fullscreen={isFullscreenForm}>
		{#if state.tree}
			{@const tree = state.tree}

			<div class="subtitle padded">
				<span class="pin" aria-hidden="true">📍</span>
				<div class="addr">{tree.address ?? 'Address unknown'}</div>
			</div>

			<div class="tabs">
				<TreeTabs {tree} observations={state.observations} />
			</div>

			<ClipboardUploader treeId={id} />

			<div class="content padded">
				{@render children()}
			</div>
		{:else if state.loading}
			<div class="loading-state"><SpinnerIcon /></div>
		{/if}
	</div>
</MapPanel>

<style>
	.tree-body {
		--action-btn-bg: light-dark(#fff, var(--gray-8));
		--action-btn-hover-bg: light-dark(var(--gray-0), var(--gray-7));

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
		flex: 1;
		min-height: 0;
	}

	.padded {
		padding: 0 var(--space-sm);
	}

	.content {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
		min-height: 0;
		scrollbar-width: none;
	}

	.subtitle {
		display: flex;
		flex-direction: row;
		align-items: center;
		gap: var(--space-xs);
		opacity: 0.6;
		font-size: var(--text-sm);

		.pin {
			font-size: 0.8em;
			flex-shrink: 0;
		}

		.addr {
			flex: 1 1;
			min-width: 0;
		}
	}

	.loading-state {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 100%;
		min-height: 100px;

		:global(svg) {
			width: 20px;
			height: 20px;
		}
	}

	.species {
		min-width: 0;
		font-style: italic;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.state-badge {
		flex-shrink: 0;
		font-size: var(--text-xs);
		font-weight: 600;
		line-height: 1.4;
		padding: var(--space-2xs) var(--space-sm);
		border-radius: var(--radius-round);
		background-color: color-mix(in srgb, var(--color-success) 16%, transparent);
		color: var(--color-success);

		&[data-state='poor'] {
			background-color: color-mix(in srgb, var(--amber-6) 16%, transparent);
			color: light-dark(var(--amber-8), var(--amber-4));
		}

		&[data-state='dead'] {
			background-color: color-mix(in srgb, var(--color-danger) 15%, transparent);
			color: var(--color-danger);
		}

		&[data-state='stump'] {
			background-color: color-mix(in srgb, var(--amber-6) 16%, transparent);
			color: light-dark(var(--amber-8), var(--amber-4));
		}

		&[data-state='gone'] {
			background-color: var(--color-surface-2);
			color: var(--color-text-muted);
		}

		&[data-state='replaced'] {
			background-color: color-mix(in srgb, var(--blue-6) 16%, transparent);
			color: light-dark(var(--blue-8), var(--blue-4));
		}
	}

	/**
	 * This is for desktops.
	 */
	@media (min-width: 1024px) {
		.content {
			overflow-y: auto;
		}
	}

	/**
	 * On mobile, the panel has a fixed height so switching tabs does not jump
	 * the layout; overflowing tab content scrolls internally.
	 **/
	@media screen and (max-width: 1023px) {
		.content {
			flex: 1 1 auto;
			min-height: 0;
			overflow-y: auto;
		}

		.tree-body.fullscreen .subtitle,
		.tree-body.fullscreen .tabs {
			display: none;
		}
	}
</style>
