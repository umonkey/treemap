<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import ToolGrid from '$lib/components/tools/ToolGrid.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { locale } from './lang';
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="tools-title">{locale.heading()}</h2>
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={620}
	modalHeight={640}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<div class="tools-modal">
		<p class="tools-intro">{locale.description()}</p>
		<div class="tools-scroll">
			<ToolGrid onSelect={() => {}} grouped />
		</div>
	</div>
</MapPanel>

<style>
	.tools-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.tools-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.tools-intro {
		flex: 0 0 auto;
		margin: 0;
		padding: 12px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.tools-scroll {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
	}

	@media screen and (max-width: 767px) {
		.tools-scroll {
			padding: 14px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
