<script lang="ts">
	import Button from '$lib/ui/button/Button.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();
</script>

<svelte:head>
	<title>Add Species</title>
</svelte:head>

<div class="species-page">
	<Form onSubmit={pageState.handleSave}>
		<TextInput
			label="Name"
			value={pageState.name}
			placeholder="Quercus robur"
			hint="The latin name. Used as the primary key, so it must be unique."
			onChange={(value) => (pageState.name = value)}
		/>

		<TextInput
			label="Local Name"
			value={pageState.local}
			placeholder="Pedunculate oak"
			onChange={(value) => (pageState.local = value)}
		/>

		<TextInput
			label="Keywords"
			value={pageState.keywords}
			hint="Separate keywords with semicolons or commas."
			onChange={(value) => (pageState.keywords = value)}
		/>

		<TextInput
			label="Wikidata ID"
			value={pageState.wikidataId}
			placeholder="Q165145"
			hint="Wikidata item id, for example Q165145. Leave empty if unknown."
			onChange={(value) => (pageState.wikidataId = value)}
		/>

		<div class="actions">
			<Button type="submit" disabled={pageState.saving}>
				{pageState.saving ? 'Creating...' : 'Create'}
			</Button>
			<Button type="secondary" link="/tools/species">Cancel</Button>
		</div>
	</Form>
</div>

<style>
	.species-page {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	@media screen and (max-width: 767px) {
		.species-page {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
