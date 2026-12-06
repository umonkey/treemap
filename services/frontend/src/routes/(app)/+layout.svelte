<script lang="ts">
	import Layout from '$lib/components/layout/Layout.svelte';
	import PrivateLoginWall from '$lib/components/layout/PrivateLoginWall.svelte';
	import { isAuthenticated } from '$lib/stores/authStore';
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
{:else if settingsState.isPrivate && !$isAuthenticated}
	<PrivateLoginWall />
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
