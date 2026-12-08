<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import JournalLog from '$lib/components/journal/JournalLog.svelte';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from '../layout.svelte.ts';

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);
	const source = $derived(layoutState.source);

	const id = $derived(page.params.id as string);
</script>

{#if source}
	<JournalLog entityType="water_source" entityId={id} />
{/if}
