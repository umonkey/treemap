<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from '../layout.svelte.ts';
	import WaterCommentThread from './WaterCommentThread.svelte';

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);

	const id = $derived(page.params.id as string);
</script>

{#if id}
	<WaterCommentThread
		entityType="water"
		entityId={id}
		onSubmitted={layoutState.applyCommentAdded}
	/>
{/if}
