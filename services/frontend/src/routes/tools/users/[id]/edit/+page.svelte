<script lang="ts">
	import { page } from '$app/state';
	import PageHeader from '$lib/ui/header/PageHeader.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import { untrack } from 'svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();
	const id = $derived(page.params.id as string);

	$effect(() => {
		if (id) {
			untrack(() => pageState.reload(id));
		}
	});
</script>

<svelte:head>
	{#if pageState.user}
		<title>User Editor: {pageState.user.name}</title>
	{/if}
</svelte:head>

<article>
	{#if pageState.loading}
		<p>Loading...</p>
	{:else if pageState.error}
		<p class="error">Error loading user: {pageState.error.description}</p>
	{:else if pageState.user}
		<PageHeader text="User Editor" />

		<Form onSubmit={pageState.handleSave}>
			<TextInput label="ID" value={pageState.user.id} onChange={() => {}} disabled />

			<TextInput
				label="Name"
				value={pageState.name}
				onChange={(value) => (pageState.name = value)}
			/>

			<TextInput label="Email" value={pageState.user.email} onChange={() => {}} disabled />

			<Buttons>
				<Button type="submit" disabled={pageState.saving}>
					{pageState.saving ? 'Saving...' : 'Save'}
				</Button>
				<Button link="/tools/users/{pageState.user.id}" type="cancel">Cancel</Button>
			</Buttons>
		</Form>
	{/if}
</article>
