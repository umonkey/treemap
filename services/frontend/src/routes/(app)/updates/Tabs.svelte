<script lang="ts">
	import { locale } from '$lib/locale';
	import { TabsLogic } from './Tabs.svelte.ts';

	const componentState = new TabsLogic();
</script>

<div class="stats-tabs" role="tablist" aria-label={locale.sideUpdates()}>
	{#each componentState.tabs as tab (tab.id)}
		<a
			class="stats-tab"
			class:is-active={tab.active}
			href={tab.link}
			role="tab"
			aria-selected={tab.active}
		>
			{tab.title}
		</a>
	{/each}
</div>

<style>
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

	@media screen and (max-width: 767px) {
		.stats-tabs {
			padding: 0 14px;
		}
	}
</style>
