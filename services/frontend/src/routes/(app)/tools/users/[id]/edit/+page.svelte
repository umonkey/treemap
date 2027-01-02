<script lang="ts">
	import { page } from '$app/state';
	import Button from '$lib/ui/button/Button.svelte';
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

<div class="user-page">
	{#if pageState.loading}
		<div class="user-state" aria-busy="true">Loading user…</div>
	{:else if pageState.error}
		<div class="user-state error" role="alert">
			Error loading user: {pageState.error.description}
		</div>
	{:else if pageState.user}
		<Form onSubmit={pageState.handleSave}>
			<TextInput label="ID" value={pageState.user.id} onChange={() => {}} disabled />

			<TextInput
				label="Name"
				value={pageState.name}
				onChange={(value) => (pageState.name = value)}
			/>

			<TextInput label="Email" value={pageState.user.email} onChange={() => {}} disabled />

			<div class="actions">
				<Button type="submit" disabled={pageState.saving}>
					{pageState.saving ? 'Saving...' : 'Save'}
				</Button>
				<Button type="secondary" link={`/tools/users/${pageState.user.id}`}>Cancel</Button>
			</div>
		</Form>
	{/if}
</div>

<style>
	.user-page {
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

	.user-state {
		padding: 28px 0;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.user-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.user-page {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
