<script lang="ts">
	import Dialog from '$lib/components/layout/Dialog.svelte';
	import ToolSelector from '$lib/components/search/ToolSelector.svelte';
	import { locale } from '$lib/locale';
	import SearchBar from './SearchBar.svelte';

	import SpeciesInput from '$lib/ui/species-input/SpeciesInput.svelte';
	import StreetInput from '$lib/ui/street-input/StreetInput.svelte';
	import AgeInput from './AgeInput.svelte';
	import StateInput from '$lib/ui/state-input/StateInput.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const buttons = [
		{
			title: 'Search',
			onClick: pageState.handleSubmit
		}
	];
</script>

<svelte:head>
	<title>{locale.sideSearch()} — {locale.appTitle()}</title>
</svelte:head>

<Dialog title={locale.searchTitle()} {buttons} blocking={false}>
	<SearchBar
		value={pageState.query}
		onInput={pageState.handleInput}
		onSearch={pageState.handleSearch}
	/>

	<div class="form">
		<StateInput value={pageState.state} onChange={pageState.handleStateChange} />

		<SpeciesInput value={pageState.species} onChange={pageState.handleSpeciesChange} />

		<StreetInput value={pageState.street} onChange={pageState.handleStreetChange} />

		<ToolSelector />

		<AgeInput value={pageState.age} onChange={pageState.handleAgeChange} />
	</div>
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: var(--space-md);
	}
</style>
