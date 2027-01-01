<script lang="ts">
	import { page } from '$app/state';
	import TabRenderer from '$lib/components/TabRenderer.svelte';
	import { authStore } from '$lib/stores/authStore.svelte';
	import type { IWaterSource } from '$lib/types';
	import { activeWaterTab, waterTabs } from './WaterTabs.svelte.ts';

	const { source }: { source: IWaterSource } = $props();

	// URL-derived, so tab links follow the URL's id rather than a payload that
	// may still be the previous source while a new one is loading.
	const id = $derived(page.params.id as string);

	const photos = $derived(source.files?.length ?? 0);
	const comments = $derived(source.comment_count ?? 0);

	const badgeForTab = (tabId: string): number | undefined => {
		if (tabId === 'photos' && photos > 0) return photos;
		if (tabId === 'comments' && comments > 0) return comments;
		return undefined;
	};

	const tabs = $derived(
		waterTabs(id, authStore.hasPermission('photo:read')).map((tab) => ({
			...tab,
			badge: badgeForTab(tab.id)
		}))
	);

	const active = $derived(
		activeWaterTab(page.url.pathname, id, authStore.hasPermission('photo:read'))?.id
	);
</script>

<TabRenderer {active} {tabs} replaceState variant="text" />
