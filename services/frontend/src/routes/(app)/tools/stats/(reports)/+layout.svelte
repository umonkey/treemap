<script lang="ts">
	import { page } from '$app/state';
	import { routes } from '$lib/routes';
	import { locale } from '../lang';

	const { children } = $props();

	const reportLinks = [
		{ href: routes.statsSpecies(), label: () => locale.reportSpecies() },
		{ href: routes.statsStreets(), label: () => locale.reportStreets() },
		{ href: routes.statsHeight(), label: () => locale.reportHeight() },
		{ href: routes.statsDiameter(), label: () => locale.reportDiameter() },
		{ href: routes.statsCircumference(), label: () => locale.reportGirth() },
		{ href: routes.statsState(), label: () => locale.reportStates() }
	];

	const isActive = (href: string) => page.url.pathname === href;
</script>

<div class="stats-reports-layout">
	<nav class="stats-report-nav" aria-label={locale.reportTypesLabel()}>
		{#each reportLinks as item (item.href)}
			<a
				class="stats-report-btn"
				class:is-active={isActive(item.href)}
				href={item.href}
				aria-current={isActive(item.href) ? 'page' : undefined}>{item.label()}</a
			>
		{/each}
	</nav>

	<div class="stats-report-view">
		{@render children()}
	</div>
</div>

<style>
	.stats-reports-layout {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 10px;
		flex: 0 0 auto;
	}

	.stats-report-nav {
		display: flex;
		flex-direction: row;
		gap: 4px;
		flex: 0 0 auto;
		overflow-x: auto;
		padding-bottom: 4px;
		-webkit-overflow-scrolling: touch;
	}

	.stats-report-view {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-width: 0;
	}

	.stats-report-btn {
		display: block;
		box-sizing: border-box;
		flex: 0 0 auto;
		width: auto;
		text-align: left;
		padding: 6px 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-secondary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		cursor: pointer;
		white-space: nowrap;
		transition:
			background var(--duration-fast) var(--ease-standard),
			color var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.stats-report-btn:hover {
		background: var(--surface-hover);
		color: var(--text-primary);
	}

	.stats-report-btn.is-active {
		background: var(--accent-soft);
		color: var(--accent-text);
		border-color: color-mix(in srgb, var(--accent) 30%, transparent);
	}
</style>
