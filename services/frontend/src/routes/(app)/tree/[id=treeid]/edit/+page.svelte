<script lang="ts">
	import { page } from '$app/stores';
	import TreeForm from '$lib/components/forms/TreeForm.svelte';
	import NotesInput from '$lib/ui/notes-input/NotesInput.svelte';
	import SpeciesInput from '$lib/ui/species-input/SpeciesInput.svelte';
	import StateInput from '$lib/ui/state-input/StateInput.svelte';
	import StreetInput from '$lib/ui/street-input/StreetInput.svelte';
	import YearInput from '$lib/ui/year-input/YearInput.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const id = $derived($page.params.id as string);

	$effect(() => {
		pageState.reload(id);
	});
</script>

{#if pageState.loading}
	<!-- Loading... -->
{:else if pageState.tree}
	<TreeForm
		onSubmit={pageState.handleConfirm}
		onCancel={pageState.handleCancel}
		saving={pageState.saving}
	>
		<SpeciesInput value={pageState.updated.species} onChange={pageState.handleSpeciesChange} />
		<StateInput value={pageState.updated.state} onChange={pageState.handleStateChange} />
		<YearInput value={pageState.updated.year} onChange={pageState.handleYearChange} />
		<NotesInput value={pageState.updated.notes} onChange={pageState.handleNotesChange} />
		<StreetInput value={pageState.tree.address} onChange={pageState.handleAddressChange} />
	</TreeForm>
{/if}
