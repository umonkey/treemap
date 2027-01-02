<script lang="ts">
	import Button from '$lib/ui/button/Button.svelte';
	import CheckInput from '$lib/ui/check-input/CheckInput.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		pageState.reload();
	});
</script>

<div class="configure-body">
	{#if pageState.loading}
		<div class="configure-state" aria-busy="true">{locale.loading()}</div>
	{:else if pageState.error}
		<div class="configure-state error" role="alert">
			{locale.error(pageState.error.description)}
		</div>
	{:else}
		<Form onSubmit={pageState.apply}>
			<TextInput
				label={locale.name()}
				value={pageState.name}
				onChange={(value) => (pageState.name = value)}
			/>

			<TextInput
				label={locale.description()}
				value={pageState.description}
				multiline
				onChange={(value) => (pageState.description = value)}
			/>

			<CheckInput
				label={locale.isPrivate()}
				value={pageState.isPrivate}
				onChange={(value) => (pageState.isPrivate = value)}
			/>

			<div class="actions">
				<Button type="submit" disabled={pageState.saving}>
					{pageState.saving ? locale.applying() : locale.apply()}
				</Button>
			</div>
		</Form>
	{/if}
</div>

<style>
	.configure-body {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
	}

	.configure-body :global(form) {
		gap: 12px;
	}

	.configure-body :global(.form-element) {
		gap: 5px;
	}

	.configure-body :global(.form-element > label > span) {
		margin-bottom: 0;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
	}

	.configure-body :global(input),
	.configure-body :global(textarea) {
		box-sizing: border-box;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		outline: none;
	}

	.configure-body :global(input) {
		height: 36px;
		padding: 0 10px;
	}

	.configure-body :global(textarea) {
		min-height: 84px;
		padding: 8px 10px;
		resize: vertical;
		line-height: 1.4;
	}

	.configure-body :global(input:focus),
	.configure-body :global(textarea:focus) {
		border-color: var(--accent);
	}

	.actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 4px;
	}

	.configure-state {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.configure-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.configure-body {
			padding: 14px 14px calc(16px + env(safe-area-inset-bottom));
		}

		.actions {
			display: grid;
			grid-template-columns: 1fr;
		}

		.actions :global(.button) {
			min-height: 40px;
			width: 100%;
		}
	}
</style>
