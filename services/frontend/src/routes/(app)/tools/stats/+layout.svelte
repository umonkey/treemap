<script lang="ts">
	import { setContext, untrack } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { formatStatNumber } from '$lib/components/stats/format';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { locale } from './lang';
	import { STATS_CONTEXT_KEY, StatsLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const state = new StatsLayoutState();

	setContext(STATS_CONTEXT_KEY, state);

	$effect(() => {
		untrack(() => state.init());
	});

	const isOverview = $derived(page.url.pathname === routes.stats());
	const isReports = $derived(page.url.pathname.startsWith(`${routes.stats()}/`) && !isOverview);
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="stats-title">{locale.heading()}</h2>
	{#if state.totalTrees !== null}
		<span class="stats-count">{locale.treesCount(formatStatNumber(state.totalTrees))}</span>
	{/if}
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={960}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<div class="stats-modal">
		<div class="stats-tabs" role="tablist" aria-label={locale.tabsLabel()}>
			<a
				class="stats-tab"
				class:is-active={isOverview}
				href={routes.stats()}
				role="tab"
				aria-selected={isOverview}>{locale.overview()}</a
			>
			<a
				class="stats-tab"
				class:is-active={isReports}
				href={routes.statsSpecies()}
				role="tab"
				aria-selected={isReports}>{locale.reports()}</a
			>
		</div>

		<div class="stats-body" class:is-reports={isReports}>
			{@render children()}
		</div>
	</div>
</MapPanel>

<style>
	.stats-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.stats-count {
		display: inline-flex;
		align-items: center;
		padding: 1px 7px;
		border-radius: var(--radius-full);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.stats-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.stats-tabs {
		display: flex;
		gap: 4px;
		padding: 0 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-solid);
		flex: 0 0 auto;
	}

	.stats-tab {
		position: relative;
		display: inline-flex;
		align-items: center;
		height: 38px;
		padding: 0 12px;
		border: 0;
		background: transparent;
		color: var(--text-secondary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		cursor: pointer;
		transition: color var(--duration-fast) var(--ease-standard);
	}

	.stats-tab:hover {
		color: var(--text-primary);
	}

	.stats-tab.is-active {
		color: var(--accent-text);
	}

	.stats-tab.is-active::after {
		content: '';
		position: absolute;
		left: 10px;
		right: 10px;
		bottom: 0;
		height: 2px;
		background: var(--accent);
		border-radius: 2px 2px 0 0;
	}

	.stats-body {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.stats-body.is-reports {
		overflow: hidden;
	}

	@media screen and (max-width: 767px) {
		.stats-tabs {
			padding: 0 14px;
		}

		.stats-body {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
