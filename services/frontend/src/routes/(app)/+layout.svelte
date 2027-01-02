<script lang="ts">
	import AccessWall from '$lib/components/layout/AccessWall.svelte';
	import Layout from '$lib/components/layout/Layout.svelte';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { settingsState } from '$lib/stores/settings.svelte';
	import { onMount } from 'svelte';

	const { children } = $props();

	onMount(() => {
		document.body.classList.add('fixed');
		return () => {
			document.body.classList.remove('fixed');
		};
	});
</script>

{#if !settingsState.loaded}
	<div class="loading" aria-busy="true"></div>
{:else if settingsState.failed}
	<AccessWall mode="missing" />
{:else if settingsState.isPrivate && !authStore.isAuthenticated}
	<AccessWall mode="unauthenticated" />
{:else if !authStore.hasPermission('tree:read')}
	<AccessWall mode="forbidden" />
{:else}
	<Layout>
		{@render children()}
	</Layout>
{/if}

<style>
	.loading {
		min-height: 100dvh;
		width: 100%;
	}
</style>
