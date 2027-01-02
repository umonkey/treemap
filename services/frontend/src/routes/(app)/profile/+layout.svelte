<script lang="ts">
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { locale } from './lang';
	import Tabs from './Tabs.svelte';

	const { children } = $props();

	const activeTab = $derived(
		page.url.pathname.endsWith('/settings')
			? 'settings'
			: page.url.pathname.endsWith('/uploads')
				? 'uploads'
				: 'profile'
	);

	const title = $derived(
		activeTab === 'settings'
			? locale.settingsTitle()
			: activeTab === 'uploads'
				? locale.uploadsTitle()
				: locale.profileTitle()
	);
</script>

<svelte:head>
	<title>{title} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="profile-title">{title}</h2>
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={600}
	modalHeight={620}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<div class="profile-modal">
		<div class="profile-tabs">
			<Tabs active={activeTab} />
		</div>

		<div class="profile-body">
			{@render children()}
		</div>
	</div>
</MapPanel>

<style>
	.profile-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.profile-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.profile-tabs {
		flex: 0 0 auto;
	}

	.profile-body {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	@media screen and (max-width: 767px) {
		.profile-body {
			padding: 14px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
