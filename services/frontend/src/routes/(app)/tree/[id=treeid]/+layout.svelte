<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import { mapBottomPadding } from '$lib/components/map/mapBottomPadding';
	import SidebarSearchInput from '$lib/components/search/SidebarSearchInput.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { hasObservationDefects } from '$lib/utils/observations';
	import { formatSpecies } from '$lib/utils/trees';
	import { sidebarState } from '$lib/stores/sidebar.svelte';
	import { hasPermission } from '$lib/stores/authStore';
	import { mapPoiStore } from '$lib/stores/mapPoi.svelte';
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
		activeTreeTab(page.url.pathname, id, $hasPermission('photo:read'))?.suffix ?? ''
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

	// The sidebar is wide on non-tab sub-pages (edit, replace),
	// and narrow on all tree tabs and inline editors.
	const narrowPaths = $derived([
		routes.treeDetails(id),
		routes.treePhotos(id),
		routes.treeMove(id),
		routes.treeComments(id),
		routes.treeObservations(id),
		routes.treeHistory(id),
		routes.treeCircumference(id),
		routes.treeDead(id),
		routes.treeDelete(id),
		routes.treeDiameter(id),
		routes.treeHeight(id),
		routes.treeEditSpecies(id),
		routes.treeEdit(id)
	]);

	$effect(() => {
		sidebarState.wide = !narrowPaths.includes(page.url.pathname);
		return () => {
			sidebarState.wide = false;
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

<div
	class="tree"
	class:wide={sidebarState.wide}
	class:loading={state.loading}
	class:fullscreen={isFullscreenForm}
	use:mapBottomPadding
>
	{#if state.tree}
		{@const tree = state.tree}
		{@const badge = stateBadge(tree.state, hasDefects)}
		{@const badgeState =
			(tree.state === 'alive' || tree.state === 'healthy') && hasDefects ? 'poor' : tree.state}

		<div class="search padded">
			<SidebarSearchInput
				value={state.query}
				onInput={state.handleInput}
				onSearch={state.handleSearch}
				onClose={() => state.handleClose(page.url.pathname)}
			/>
		</div>

		<div class="header padded">
			<div class="title">
				<span class="species">
					<QuickEdit url={routes.treeEditSpecies(id)}>{formatSpecies(tree.species)}</QuickEdit>
				</span>
				{#if badge}
					<span class="state-badge" data-state={badgeState}>{badge}</span>
				{/if}
			</div>
			<button
				class="close"
				aria-label={locale.editCancel()}
				onclick={() => state.handleClose(page.url.pathname)}
			>
				<CloseIcon />
			</button>
		</div>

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
	{:else if state.error || (state.statusCode !== undefined && state.statusCode !== 200)}
		<div class="search padded">
			<SidebarSearchInput
				value={state.query}
				onInput={state.handleInput}
				onSearch={state.handleSearch}
				onClose={() => state.handleClose(page.url.pathname)}
			/>
		</div>

		<div class="header padded">
			<div class="title">
				<span
					>{state.statusCode === 404
						? locale.treeNotFound()
						: (state.error?.description ?? locale.treeNotFound())}</span
				>
			</div>
			<button
				class="close"
				aria-label={locale.editCancel()}
				onclick={() => state.handleClose(page.url.pathname)}
			>
				<CloseIcon />
			</button>
		</div>
	{/if}
</div>

<style>
	.tree {
		z-index: 2;

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);

		padding: var(--space-sm) 0;
		line-height: 1.5em;

		/* Default positioning for small phones */
		position: fixed;
		bottom: 0px;

		width: 100%;
		min-height: 132px;
		box-sizing: border-box;
		background-color: var(--color-surface-1);
		border-top-left-radius: var(--radius-md);
		border-top-right-radius: var(--radius-md);
		border-right: 1px solid var(--color-border);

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

		/* The search row is desktop-only. */
		.search {
			display: none;
		}

		.header {
			display: flex;
			flex-direction: row;
			gap: var(--space-xs);

			.close {
				flex-basis: 30px;
				flex-grow: 0;
				flex-shrink: 0;

				width: 30px;
				height: 30px;
				cursor: pointer;

				background-color: transparent;
				border: none;
				color: var(--color-text);
				opacity: 0.5;
			}
		}

		.title {
			flex-grow: 1;
			flex-shrink: 1;
			min-width: 0;
			display: flex;
			flex-direction: row;
			align-items: center;
			gap: var(--space-sm);
			font-size: 120%;
			line-height: 30px;

			.species {
				min-width: 0;
				font-style: italic;
				white-space: nowrap;
				overflow: hidden;
				text-overflow: ellipsis;
			}

			.state-badge {
				flex-shrink: 0;
				font-size: 11px;
				font-weight: 600;
				line-height: 1.4;
				padding: 2px var(--space-sm);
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
		}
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
		font-size: 0.9rem;

		.pin {
			font-size: 0.8em;
			flex-shrink: 0;
		}

		.addr {
			flex: 1 1;
			min-width: 0;
		}
	}

	/* Make it narrow on large mobile devices */
	@media (min-width: 600px) and (max-width: 1023px) {
		.tree {
			width: 500px;
			left: calc((100vw - 500px) / 2);
			border-width: 0;
		}
	}

	/**
	 * This is for desktops.
	 */
	@media (min-width: 1024px) {
		.tree {
			position: fixed;
			top: 0;
			left: 0;
			width: var(--sidebar-width-desktop);
			height: 100vh;
			border-radius: 0px;
			border-left: 0;

			&.wide {
				width: var(--sidebar-width-desktop-wide);
			}

			.title {
				margin-bottom: var(--space-sm);
			}

			/* The header icon actions move to the search row on desktop. */
			.header .close {
				display: none;
			}

			.search {
				display: block;
				margin-bottom: var(--space-md);
			}
		}

		.content {
			overflow-y: auto;
		}
	}

	/**
	 * On mobile, the panel has a fixed 50dvh height so switching tabs does not
	 * jump the layout; overflowing tab content scrolls internally.
	 **/
	@media screen and (max-width: 1023px) {
		.tree {
			position: fixed;
			bottom: var(--bottom-nav-height);
			height: 50dvh;
			padding-bottom: var(--space-sm);
			border-width: 0;
			overflow: hidden;

			animation: slideUp 0.2s ease-out;

			.content {
				flex: 1 1 auto;
				min-height: 0;
				overflow-y: auto;
			}
		}

		.tree.fullscreen {
			top: 0;
			bottom: 0;
			left: 0;
			width: 100%;
			height: 100dvh;
			border-radius: 0;
			z-index: calc(var(--z-mobile-nav) + 1);

			.subtitle,
			.tabs {
				display: none;
			}
		}
	}

	@keyframes slideUp {
		from {
			transform: translateY(100%);
		}
		to {
			transform: translateY(0);
		}
	}
</style>
