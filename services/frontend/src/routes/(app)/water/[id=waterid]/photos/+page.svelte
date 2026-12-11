<script lang="ts">
	import { getContext } from 'svelte';
	import Gallery from '$lib/components/photos/Gallery.svelte';
	import { locale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from '../layout.svelte.ts';

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);
</script>

{#if layoutState.source}
	{#if authStore.hasPermission('photo:read')}
		{@const source = layoutState.source}

		<Gallery
			id={source.id}
			count={source.files?.length}
			targetType="water"
			canUpload={authStore.hasPermission('water:manage')}
		/>
	{:else}
		<p>{locale.photoReadDenied()}</p>
	{/if}
{/if}
