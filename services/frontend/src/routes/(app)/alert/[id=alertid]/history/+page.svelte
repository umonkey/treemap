<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import JournalLog from '$lib/components/journal/JournalLog.svelte';
	import { ALERT_CONTEXT_KEY, type AlertLayoutState } from '../layout.svelte.ts';

	const layoutState = getContext<AlertLayoutState>(ALERT_CONTEXT_KEY);
	const alert = $derived(layoutState.alert);

	const id = $derived(page.params.id as string);
</script>

{#if alert}
	<JournalLog entityType="alert" entityId={id} />
{/if}
