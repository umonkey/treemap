<script lang="ts">
	import { getContext } from 'svelte';
	import Gallery from '$lib/components/photos/Gallery.svelte';
	import { locale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { ALERT_CONTEXT_KEY, type AlertLayoutState } from '../layout.svelte.ts';

	const layoutState = getContext<AlertLayoutState>(ALERT_CONTEXT_KEY);
</script>

{#if layoutState.alert}
	{#if authStore.hasPermission('photo:read')}
		{@const alert = layoutState.alert}

		<Gallery
			id={alert.id}
			count={alert.photo_count}
			targetType="alert"
			canUpload={authStore.hasPermission('photo:create')}
		/>
	{:else}
		<p>{locale.photoReadDenied()}</p>
	{/if}
{/if}
