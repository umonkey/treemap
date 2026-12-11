<script lang="ts">
	import { page } from '$app/state';
	import TabRenderer from '$lib/components/TabRenderer.svelte';
	import { authStore } from '$lib/stores/authStore.svelte';
	import type { IUserWithRights } from '$lib/types';
	import { activeUserTab, userTabs } from './UserTabs.svelte.ts';

	const { userWithRights }: { userWithRights: IUserWithRights } = $props();

	const id = $derived(page.params.id as string);

	const photos = $derived(userWithRights.user.files_count ?? 0);
	const comments = $derived(userWithRights.user.comments_count ?? 0);

	const tabs = $derived(
		userTabs(id, authStore.hasPermission('photo:read')).map((tab) => ({
			...tab,
			badge:
				tab.id === 'photos'
					? photos > 0
						? photos
						: undefined
					: tab.id === 'comments' && comments > 0
						? comments
						: undefined
		}))
	);

	const active = $derived(
		activeUserTab(page.url.pathname, id, authStore.hasPermission('photo:read'))?.id
	);
</script>

<TabRenderer {active} {tabs} replaceState />
