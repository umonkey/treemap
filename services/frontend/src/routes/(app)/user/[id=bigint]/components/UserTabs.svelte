<script lang="ts">
	import { page } from '$app/state';
	import TabRenderer from '$lib/components/TabRenderer.svelte';
	import { authStore } from '$lib/stores/authStore.svelte';
	import type { IUserRead } from '$lib/types';
	import { activeUserTab, userTabs } from './UserTabs.svelte.ts';

	const { user }: { user: IUserRead } = $props();

	const id = $derived(page.params.id as string);

	const photos = $derived(user.files_count ?? 0);
	const comments = $derived(user.comments_count ?? 0);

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

<TabRenderer {active} {tabs} replaceState variant="text" />
