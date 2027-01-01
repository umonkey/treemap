<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import Tabs from './Tabs.svelte';
	import '$lib/styles/data-feed.css';

	const { children } = $props();
</script>

<svelte:head>
	<title>{locale.sideUpdates()}</title>
</svelte:head>

<MapPanel
	title={locale.sideUpdates()}
	onClose={() => goto(routes.home())}
	modal
	modalWidth={620}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
>
	<div class="updates-modal">
		<Tabs />
		<div class="updates-feed-wrap">
			{@render children()}
		</div>
	</div>
</MapPanel>

<style>
	.updates-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.updates-feed-wrap {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 0 16px 16px;
	}

	@media screen and (max-width: 767px) {
		.updates-feed-wrap {
			padding: 0 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
