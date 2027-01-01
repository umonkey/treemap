<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';

	const { children } = $props();
</script>

<svelte:head>
	<title>{appLocale.reportTitle()} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="report-title">{appLocale.reportTitle()}</h2>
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
	<div class="report-modal">
		{@render children()}
	</div>
</MapPanel>

<style>
	.report-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.report-modal {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	@media screen and (max-width: 767px) {
		.report-modal {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
