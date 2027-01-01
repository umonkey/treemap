<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { locale } from './lang';

	const { children } = $props();
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="configure-title">{locale.title()}</h2>
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={520}
	modalHeight={480}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<AuthWrapper permission="instance:manage">
		{@render children()}
	</AuthWrapper>
</MapPanel>

<style>
	.configure-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}
</style>
