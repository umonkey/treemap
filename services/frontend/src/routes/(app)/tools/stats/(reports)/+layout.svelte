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
		display: grid;
		grid-template-columns: 184px minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr);
		gap: 14px;
		align-items: stretch;
		flex: 1 1 auto;
		min-height: 0;
	}

	.stats-report-nav {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-height: 0;
		overflow-y: auto;
		padding-right: 4px;
	}

	.stats-report-view {
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
		overflow-y: auto;
	}

	.stats-report-btn {
		display: block;
		box-sizing: border-box;
		width: 100%;
		text-align: left;
		padding: 8px 10px;
		border: 1px solid transparent;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-secondary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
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

	@media screen and (max-width: 767px) {
		.stats-reports-layout {
			grid-template-columns: 1fr;
			grid-template-rows: auto minmax(0, 1fr);
			gap: 10px;
		}

		.stats-report-nav {
			flex-direction: row;
			overflow-x: auto;
			overflow-y: hidden;
			padding-right: 0;
			padding-bottom: 4px;
			-webkit-overflow-scrolling: touch;
		}

		.stats-report-btn {
			width: auto;
			flex: 0 0 auto;
			border-color: var(--border);
			background: var(--surface-solid);
			padding: 6px 10px;
		}
	}
</style>
