<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import ToolSelector from '$lib/components/search/ToolSelector.svelte';
	import { locale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import Button from '$lib/ui/button/Button.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import SpeciesInput from '$lib/ui/species-input/SpeciesInput.svelte';
	import StateInput from '$lib/ui/state-input/StateInput.svelte';
	import StreetInput from '$lib/ui/street-input/StreetInput.svelte';
	import AgeInput from './AgeInput.svelte';
	import { PageState } from './page.svelte';
	import SearchBar from './SearchBar.svelte';

	const pageState = new PageState();
</script>

<svelte:head>
	<title>{locale.sideSearch()} — {locale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="search-title">{locale.searchTitle()}</h2>
{/snippet}

<MapPanel onClose={() => goto(routes.home())} modal modalWidth={460} dividedHeader {header}>
	<div class="search-page">
		<Form onSubmit={pageState.handleSubmit}>
			<SearchBar
				value={pageState.query}
				onInput={pageState.handleInput}
				onSearch={pageState.handleSearch}
			/>

			<StateInput value={pageState.state} onChange={pageState.handleStateChange} />

			<SpeciesInput value={pageState.species} onChange={pageState.handleSpeciesChange} />

			<StreetInput value={pageState.street} onChange={pageState.handleStreetChange} />

			<ToolSelector />

			<AgeInput value={pageState.age} onChange={pageState.handleAgeChange} />

			<div class="search-actions">
				<Button type="submit">{locale.searchTitle()}</Button>
			</div>
		</Form>
	</div>
</MapPanel>

<style>
	.search-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.search-page {
		display: flex;
		flex-direction: column;
		min-height: 0;
	}

	.search-page :global(form) {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.search-page :global(.form-element) {
		gap: 5px;
	}

	.search-page :global(.form-element > label > span) {
		display: block;
		margin-bottom: 0;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
	}

	.search-page :global(.form-element .hint) {
		display: none;
	}

	.search-page :global(.form-element .group .inner) {
		flex: 1 1 auto;
		min-width: 0;
	}

	.search-page :global(.form-element input),
	.search-page :global(.form-element select) {
		box-sizing: border-box;
		width: 100%;
		height: 36px;
		padding: 0 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		outline: none;
	}

	.search-page :global(.form-element input:focus),
	.search-page :global(.form-element select:focus) {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.search-page :global(.form-element .dropdown-select .trigger) {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2);
		width: 100%;
		height: 36px;
		padding: 0 10px;
		box-sizing: border-box;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		line-height: 1.2;
		text-align: left;
		cursor: pointer;
		outline: none;
	}

	.search-page :global(.form-element .dropdown-select .trigger:focus-visible),
	.search-page :global(.form-element .dropdown-select .trigger.drop) {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.search-page :global(.form-element .dropdown-select .trigger .icon) {
		display: inline-flex;
		align-items: center;
		color: var(--text-muted);
	}

	.search-page :global(.form-element .dropdown-select .options),
	.search-page :global(.form-element .options) {
		list-style: none;
		margin: 4px 0 0;
		padding: 4px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		box-shadow: var(--shadow-md);
		max-height: 220px;
		overflow-y: auto;
	}

	.search-page :global(.form-element .dropdown-select .options li),
	.search-page :global(.form-element .options li) {
		border: 0;
	}

	.search-page :global(.form-element .dropdown-select .option),
	.search-page :global(.form-element .options .option) {
		display: block;
		width: 100%;
		padding: 7px 8px;
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		line-height: 1.3;
		text-align: left;
		cursor: pointer;
	}

	.search-page :global(.form-element .dropdown-select .option:hover),
	.search-page :global(.form-element .dropdown-select .option.selected),
	.search-page :global(.form-element .options .option:hover),
	.search-page :global(.form-element .options .option.selected) {
		background: var(--surface-hover);
	}

	.search-page :global(.form-element .species-input .input-wrap) {
		display: flex;
		align-items: center;
		width: 100%;
		height: 36px;
		box-sizing: border-box;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
	}

	.search-page :global(.form-element .species-input .input-wrap.drop) {
		border-bottom-left-radius: var(--radius-control);
		border-bottom-right-radius: var(--radius-control);
	}

	.search-page :global(.form-element .species-input .input-wrap:focus-within) {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.search-page :global(.form-element .species-input .input-wrap input) {
		flex: 1 1 auto;
		min-width: 0;
		height: 100%;
		padding: 0 10px;
		border: 0;
		border-radius: 0;
		background: transparent;
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		line-height: 1.2;
		outline: none;
	}

	.search-page :global(.form-element .species-input .clock-btn) {
		display: inline-flex;
		align-items: center;
		height: 100%;
		padding: 0 10px;
		border: 0;
		background: transparent;
		color: var(--text-muted);
		cursor: pointer;
	}

	.search-page :global(.form-element .species-input .clock-btn:hover),
	.search-page :global(.form-element .species-input .clock-btn.active) {
		color: var(--text-primary);
	}

	.search-page :global(.form-element .species-input .clock-icon) {
		display: inline-flex;
		width: 16px;
		height: 16px;
	}

	.search-page :global(.form-element .species-input .options) {
		border-top: 1px solid var(--border-strong);
	}

	.search-page :global(.form-element .species-input .option small) {
		opacity: 0.55;
	}

	.search-page :global(.form-element .drop input) {
		border-bottom: 1px solid var(--border-strong);
		border-bottom-left-radius: var(--radius-control);
		border-bottom-right-radius: var(--radius-control);
	}

	.search-page :global(.form-element .options li) {
		padding: 7px 8px;
		border: 0;
		border-radius: var(--radius-control);
		font-size: var(--text-sm);
		cursor: pointer;
	}

	.search-page :global(.form-element .options li:hover) {
		background: var(--surface-hover);
	}

	.search-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 2px;
	}

	@media screen and (max-width: 767px) {
		.search-page :global(.form-element input),
		.search-page :global(.form-element select),
		.search-page :global(.form-element .dropdown-select .trigger),
		.search-page :global(.form-element .species-input .input-wrap) {
			height: 44px;
		}

		.search-actions :global(.button) {
			width: 100%;
			min-height: 44px;
		}
	}
</style>
