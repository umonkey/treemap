<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { locale as appLocale } from '$lib/locale';
	import Button from '$lib/ui/button/Button.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import { ALERT_CONTEXT_KEY, type AlertLayoutState } from '../layout.svelte.ts';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const layoutState = getContext<AlertLayoutState>(ALERT_CONTEXT_KEY);

	const pageState = new PageState();

	const id = $derived(page.params.id as string);

	$effect(() => {
		if (layoutState.alert) {
			pageState.init(layoutState.alert);
		}
	});
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

{#if layoutState.alert}
	<div class="alert-edit-body">
		<Form onSubmit={() => pageState.handleSave(id, layoutState.applyUpdate)}>
			{#if pageState.error}
				<div class="error" role="alert">{pageState.error}</div>
			{/if}

			<div class="form-field">
				<label class="form-label" for="alert-description">{locale.descriptionAriaLabel()}</label>
				<textarea
					id="alert-description"
					placeholder={locale.descriptionPlaceholder()}
					rows="5"
					bind:value={pageState.description}
				></textarea>
			</div>

			<div class="form-actions">
				<Button
					type="cancel"
					disabled={pageState.saving}
					onClick={() => pageState.handleCancel(id)}
				>
					{appLocale.editCancel()}
				</Button>
				<Button type="submit" disabled={!pageState.canSave}>
					{pageState.saving ? locale.savingButton() : locale.saveButton()}
				</Button>
			</div>
		</Form>
	</div>
{/if}

<style>
	.alert-edit-body {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 14px 16px 16px;
	}

	.alert-edit-body :global(form) {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.form-field {
		display: flex;
		flex-direction: column;
		gap: 5px;
	}

	.form-label {
		font-size: 11px;
		font-weight: 700;
		color: var(--text-secondary);
	}

	textarea {
		box-sizing: border-box;
		min-height: 120px;
		padding: 8px 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		line-height: 1.4;
		resize: vertical;
		outline: none;
	}

	textarea:focus {
		border-color: var(--accent);
	}

	.error {
		margin: 0;
		padding: 8px 10px;
		border-radius: var(--radius-control);
		background: var(--status-hazard-soft);
		color: var(--status-hazard);
		font-size: var(--text-xs);
		font-weight: 600;
	}

	.form-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 4px;
	}

	.form-actions :global(.button) {
		white-space: nowrap;
	}

	textarea:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media screen and (max-width: 767px) {
		.alert-edit-body {
			flex: 1 1 auto;
			min-height: 0;
			padding: 14px 14px 0;
		}

		.alert-edit-body :global(form) {
			flex: 1 1 auto;
			min-height: 0;
		}

		.form-actions {
			position: sticky;
			bottom: 0;
			margin: auto -14px 0;
			padding: 12px 14px calc(12px + env(safe-area-inset-bottom));
			background: var(--surface-solid);
			border-top: 1px solid var(--border);
			display: grid;
			grid-template-columns: 1fr 1fr;
			gap: 10px;
		}

		.form-actions :global(.button) {
			height: 44px;
		}
	}
</style>
