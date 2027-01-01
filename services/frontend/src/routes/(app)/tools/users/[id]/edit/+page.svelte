<script lang="ts">
	import { page } from '$app/state';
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
				<button class="user-btn primary" type="submit" disabled={pageState.saving}>
					{pageState.saving ? 'Saving...' : 'Save'}
				</button>
				<a class="user-btn" href={`/tools/users/${pageState.user.id}`}>Cancel</a>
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

	.user-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 36px;
		padding: 0 14px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.user-btn:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.user-btn.primary {
		border-color: transparent;
		background: var(--accent);
		color: var(--text-inverse);
	}

	.user-btn.primary:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.user-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.user-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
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
