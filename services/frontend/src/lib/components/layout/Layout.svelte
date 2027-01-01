<script lang="ts">
	import ContextMenu from '$lib/components/map/ContextMenu.svelte';
	import MapLibre from '$lib/components/map/MapLibre.svelte';
	import PhotoContextMenu from '$lib/components/photos/PhotoContextMenu.svelte';
	import UploadContextMenu from '$lib/components/photos/UploadContextMenu.svelte';
	import TreeContextMenu from '$lib/components/tree/TreeContextMenu.svelte';

	import { page } from '$app/stores';
	import { searchStore } from '$lib/stores/searchStore.svelte';

	const { children } = $props();

	const q = $derived($page.url.searchParams.get('q'));

	$effect(() => {
		if (q !== undefined && q !== null) {
			searchStore.set(q);
		}
	});
</script>

<div class="layout">
	<main>
		<MapLibre />
	</main>
</div>

{@render children()}
<TreeContextMenu />
<ContextMenu />
<PhotoContextMenu />
<UploadContextMenu />

<style>
	.layout {
		position: relative;
		width: 100%;
		height: 100dvh;
		overflow: hidden;
		box-sizing: border-box;

		main {
			width: 100%;
			height: 100%;
			z-index: var(--z-map);
		}
	}
</style>
