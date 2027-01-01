<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { locale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from '../layout.svelte.ts';
	import { PageState } from './page.svelte';

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);

	const pageState = new PageState();

	const id = $derived(page.params.id as string);
	const canManage = $derived(authStore.hasPermission('water:manage'));

	const statuses = [
		{ id: 'operational', label: locale.waterStatus('operational') },
		{ id: 'dead', label: locale.waterStatus('dead') },
		{ id: 'gone', label: locale.waterStatus('gone') }
	];

	$effect(() => {
		if (!canManage) {
			goto(routes.waterDetails(id));
		}
	});

	$effect(() => {
		if (layoutState.source) {
			pageState.init(layoutState.source);
		}
	});
</script>

{#if canManage && layoutState.source}
	<div class="water-edit-body">
		<Form onSubmit={() => pageState.handleConfirm(id, layoutState.applyUpdate)}>
			<div class="form-field">
				<span class="form-label" id="editStatusLabel">{locale.statusLabel()}</span>
				<div class="status-chip-grid" role="radiogroup" aria-labelledby="editStatusLabel">
					{#each statuses as status (status.id)}
						<button
							type="button"
							class="status-chip"
							class:is-active={pageState.status === status.id}
							role="radio"
							aria-checked={pageState.status === status.id}
							data-status-val={status.id}
							onclick={() => pageState.handleStatusChange(status.id)}
						>
							<span class="status-chip-dot" data-status={status.id}></span>
							{status.label}
						</button>
					{/each}
				</div>
			</div>

			{#if pageState.error}
				<p class="error">{pageState.error}</p>
			{/if}

			<div class="form-actions">
				<button
					type="button"
					class="form-btn-cancel"
					disabled={pageState.saving}
					onclick={() => pageState.handleCancel(id)}
				>
					{locale.editCancel()}
				</button>
				<button type="submit" class="metric-editor-save" disabled={pageState.saving}>
					{locale.editSave()}
				</button>
			</div>
		</Form>
	</div>
{/if}

<style>
	.water-edit-body {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 14px 16px 16px;
	}

	.water-edit-body :global(form) {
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

	.status-chip-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 6px;
	}

	.status-chip {
		height: 36px;
		padding: 0 8px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-secondary);
		font-family: inherit;
		font-size: var(--text-xs);
		font-weight: 600;
		text-transform: capitalize;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard),
			color var(--duration-fast) var(--ease-standard);
	}

	.status-chip:hover {
		background: var(--surface-hover);
		color: var(--text-primary);
	}

	.status-chip-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		flex: 0 0 auto;
		background: var(--status-healthy);
	}

	.status-chip-dot[data-status='dead'] {
		background: var(--status-hazard);
	}

	.status-chip-dot[data-status='gone'] {
		background: var(--text-muted);
	}

	.status-chip.is-active {
		color: var(--text-primary);
		background: var(--accent-soft);
		border-color: var(--accent);
	}

	.status-chip[data-status-val='operational'].is-active {
		background: var(--status-healthy-soft);
		border-color: var(--status-healthy);
		color: var(--status-healthy);
	}

	.status-chip[data-status-val='dead'].is-active {
		background: var(--status-hazard-soft);
		border-color: var(--status-hazard);
		color: var(--status-hazard);
	}

	.status-chip[data-status-val='gone'].is-active {
		background: var(--surface-active);
		border-color: var(--text-muted);
	}

	.error {
		color: var(--color-danger);
		margin: 0;
		font-size: var(--text-sm);
	}

	.form-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 4px;
	}

	.form-btn-cancel,
	.metric-editor-save {
		height: 36px;
		padding: 0 14px;
		border-radius: var(--radius-control);
		font-family: inherit;
		font-size: var(--text-xs);
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
	}

	.form-btn-cancel {
		border: 1px solid var(--border-strong);
		background: var(--surface-solid);
		color: var(--text-primary);
	}

	.form-btn-cancel:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.metric-editor-save {
		border: none;
		background: var(--accent);
		color: var(--text-inverse);
		font-weight: 700;
	}

	.metric-editor-save:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.form-btn-cancel:disabled,
	.metric-editor-save:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.form-btn-cancel:focus-visible,
	.metric-editor-save:focus-visible,
	.status-chip:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media screen and (max-width: 767px) {
		.water-edit-body {
			flex: 1 1 auto;
			min-height: 0;
			padding: 14px 14px 0;
		}

		.water-edit-body :global(form) {
			flex: 1 1 auto;
			min-height: 0;
		}

		.status-chip {
			height: 44px;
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

		.form-btn-cancel,
		.metric-editor-save {
			height: 44px;
		}
	}
</style>
