<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { ALERT_CONTEXT_KEY, type AlertLayoutState } from '../layout.svelte.ts';
	import AlertCommentThread from './AlertCommentThread.svelte';

	const layoutState = getContext<AlertLayoutState>(ALERT_CONTEXT_KEY);

	const id = $derived(page.params.id as string);
</script>

{#if id}
	<AlertCommentThread
		entityType="alert"
		entityId={id}
		onSubmitted={layoutState.applyCommentAdded}
	/>
{/if}
