<script lang="ts">
	import { page } from '$app/state';
	import TabRenderer from '$lib/components/TabRenderer.svelte';
	import type { IObservation, ISingleTree } from '$lib/types';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { countObservations } from '$lib/utils/observations';
	import { activeTreeTab, treeTabs } from './TreeTabs.svelte.ts';

	const { tree, observations = null }: { tree: ISingleTree; observations?: IObservation | null } =
		$props();

	// URL-derived, so tab links follow the URL's id rather than a payload that
	// may still be the previous tree while a new one is loading.
	const id = $derived(page.params.id as string);

	const photos = $derived(tree.files?.length ?? 0);
	const comments = $derived(tree.comment_count ?? 0);
	const observationCount = $derived(countObservations(observations));

	const badgeForTab = (tabId: string): number | undefined => {
		if (tabId === 'photos' && photos > 0) return photos;
		if (tabId === 'observations' && observationCount > 0) return observationCount;
		if (tabId === 'comments' && comments > 0) return comments;
		return undefined;
	};

	const tabs = $derived(
		treeTabs(id, authStore.hasPermission('photo:read')).map((tab) => ({
			...tab,
			badge: badgeForTab(tab.id)
		}))
	);

	const active = $derived(
		activeTreeTab(page.url.pathname, id, authStore.hasPermission('photo:read'))?.id
	);
</script>

<TabRenderer {active} {tabs} replaceState variant="text" />
