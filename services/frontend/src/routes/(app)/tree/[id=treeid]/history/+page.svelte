<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import JournalLog from '$lib/components/journal/JournalLog.svelte';
	import { TREE_CONTEXT_KEY, type TreeLayoutState } from '../layout.svelte.ts';

	const layoutState = getContext<TreeLayoutState>(TREE_CONTEXT_KEY);
	const tree = $derived(layoutState.tree);

	const id = $derived(page.params.id as string);
</script>

{#if tree}
	<JournalLog entityType="tree" entityId={id} />
{/if}
