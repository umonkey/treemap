<script lang="ts">
	/**
	 * This form lets the user fill in details for the new tree,
	 * sends the tree to the API, then reports success to the container.
	 */

	import TreeForm from '$lib/components/forms/TreeForm.svelte';
	import { locale } from '$lib/locale';
	import { treeStore } from '$lib/stores/treeStore.svelte';
	import NotesInput from '$lib/ui/notes-input/NotesInput.svelte';
	import SpeciesInput from '$lib/ui/species-input/SpeciesInput.svelte';
	import StateInput from '$lib/ui/state-input/StateInput.svelte';
	import YearInput from '$lib/ui/year-input/YearInput.svelte';
	import { editor } from './hooks';

	const { id }: { id: string } = $props();

	const { loading, busy, loadError, saveError, species, currentState, year, notes, save, close } =
		$derived(editor(id));

	const tree = $derived(treeStore.get(id));
</script>

{#if $loading}
	<!-- loading -->
{:else if $loadError}
	<p>{$loadError}</p>
{:else if tree}
	<TreeForm onSubmit={save} onCancel={close} saving={$busy}>
		<p>{locale.replaceHint()}</p>

		<SpeciesInput value={$species} onChange={(value: string) => species.set(value)} />
		<StateInput value={$currentState} onChange={(value: string) => currentState.set(value)} />
		<NotesInput value={$notes} onChange={(value: string) => notes.set(value)} />
		<YearInput value={$year} onChange={(value: number) => year.set(value)} />

		{#if $saveError}
			<p>{$saveError}</p>
		{/if}
	</TreeForm>
{/if}
