<script lang="ts">
	import { page } from '$app/state';
	import type { IAlert } from '$lib/api/alerts';
	import TabRenderer from '$lib/components/TabRenderer.svelte';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { activeAlertTab, alertTabs } from './AlertTabs.svelte.ts';

	const { alert }: { alert: IAlert } = $props();

	// URL-derived, so tab links follow the URL's id rather than a payload that
	// may still be the previous alert while a new one is loading.
	const id = $derived(page.params.id as string);

	const photos = $derived(alert.photo_count ?? 0);
	const comments = $derived(alert.comment_count ?? 0);

	const badgeForTab = (tabId: string): number | undefined => {
		if (tabId === 'photos' && photos > 0) return photos;
		if (tabId === 'comments' && comments > 0) return comments;
		return undefined;
	};

	const tabs = $derived(
		alertTabs(id, authStore.hasPermission('photo:read')).map((tab) => ({
			...tab,
			badge: badgeForTab(tab.id)
		}))
	);

	const active = $derived(
		activeAlertTab(page.url.pathname, id, authStore.hasPermission('photo:read'))?.id
	);
</script>

<TabRenderer {active} {tabs} replaceState variant="text" />
