<script lang="ts">
	import { page } from '$app/stores';
	import { locale } from '$lib/locale';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import NotesInput from '$lib/ui/notes-input/NotesInput.svelte';
	import SpeciesInput from '$lib/ui/species-input/SpeciesInput.svelte';
	import StreetInput from '$lib/ui/street-input/StreetInput.svelte';
	import YearInput from '$lib/ui/year-input/YearInput.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const id = $derived($page.params.id as string);

	const states = [
		{ id: 'alive', label: locale.stateAlive() },
		{ id: 'dead', label: locale.stateDead() },
		{ id: 'replaced', label: locale.stateReplaced() },
		{ id: 'gone', label: locale.stateGone() },
		{ id: 'error', label: locale.stateError() },
		{ id: 'stump', label: locale.stateStump() }
	];

	$effect(() => {
		pageState.reload(id);
	});
</script>

{#if pageState.loading}
	<!-- Loading... -->
{:else if pageState.tree}
	<div class="tree-edit-body">
		<Form onSubmit={pageState.handleConfirm}>
			<AuthWrapper>
				<SpeciesInput value={pageState.updated.species} onChange={pageState.handleSpeciesChange} />

				<div class="form-field">
					<span class="form-label" id="editStateLabel">{locale.stateLabel()}</span>
					<div class="state-chip-grid" role="radiogroup" aria-labelledby="editStateLabel">
						{#each states as state (state.id)}
							<button
								type="button"
								class="state-chip"
								class:is-active={pageState.updated.state === state.id}
								role="radio"
								aria-checked={pageState.updated.state === state.id}
								data-state-val={state.id}
								onclick={() => pageState.handleStateChange(state.id)}
							>
								<span class="state-chip-dot" data-state={state.id}></span>
								{state.label}
							</button>
						{/each}
					</div>
				</div>

				<YearInput value={pageState.updated.year} onChange={pageState.handleYearChange} />

				<StreetInput value={pageState.updated.address} onChange={pageState.handleAddressChange} />

				<NotesInput value={pageState.updated.notes} onChange={pageState.handleNotesChange} />
			</AuthWrapper>

			<div class="form-actions">
				<button
					type="button"
					class="form-btn-cancel"
					disabled={pageState.saving}
					onclick={pageState.handleCancel}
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
	.tree-edit-body {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 14px 16px 16px;
	}

	.tree-edit-body :global(form) {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.tree-edit-body :global(.form-element) {
		gap: 5px;
	}

	.tree-edit-body :global(.form-element > label > span) {
		margin-bottom: 0;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
	}

	.tree-edit-body :global(.form-element .hint) {
		display: none;
	}

	.tree-edit-body :global(input),
	.tree-edit-body :global(textarea) {
		box-sizing: border-box;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		outline: none;
	}

	.tree-edit-body :global(input) {
		height: 36px;
		padding: 0 10px;
	}

	.tree-edit-body :global(textarea) {
		min-height: 84px;
		padding: 8px 10px;
		resize: vertical;
		line-height: 1.4;
	}

	.tree-edit-body :global(input:focus),
	.tree-edit-body :global(textarea:focus) {
		border-color: var(--accent);
	}

	.tree-edit-body :global(.species-input .input-wrap) {
		height: 36px;
		border-color: var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
	}

	.tree-edit-body :global(.species-input .input-wrap:focus-within) {
		border-color: var(--accent);
	}

	.tree-edit-body :global(.species-input .input-wrap input) {
		height: auto;
		padding: 0 10px;
		border: none;
		border-radius: 0;
		background: transparent;
	}

	.tree-edit-body :global(.species-input .clock-btn) {
		padding: 0 10px;
		color: var(--text-muted);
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

	.state-chip-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 6px;
	}

	.state-chip {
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

	.state-chip:hover {
		background: var(--surface-hover);
		color: var(--text-primary);
	}

	.state-chip-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		flex: 0 0 auto;
		background: var(--status-healthy);
	}

	.state-chip-dot[data-state='dead'] {
		background: var(--status-hazard);
	}

	.state-chip-dot[data-state='replaced'] {
		background: var(--status-heritage);
	}

	.state-chip-dot[data-state='gone'] {
		background: var(--text-muted);
	}

	.state-chip-dot[data-state='error'] {
		background: var(--status-watch);
	}

	.state-chip-dot[data-state='stump'] {
		background: var(--border-strong);
	}

	.state-chip.is-active {
		color: var(--text-primary);
		background: var(--accent-soft);
		border-color: var(--accent);
	}

	.state-chip[data-state-val='dead'].is-active {
		background: var(--status-hazard-soft);
		border-color: var(--status-hazard);
		color: var(--status-hazard);
	}

	.state-chip[data-state-val='replaced'].is-active {
		background: var(--status-heritage-soft);
		border-color: var(--status-heritage);
		color: var(--status-heritage);
	}

	.state-chip[data-state-val='error'].is-active {
		background: var(--status-watch-soft);
		border-color: var(--status-watch);
		color: var(--status-watch);
	}

	.state-chip[data-state-val='gone'].is-active,
	.state-chip[data-state-val='stump'].is-active {
		background: var(--surface-active);
		border-color: var(--text-muted);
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
	.state-chip:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media screen and (max-width: 767px) {
		.tree-edit-body {
			flex: 1 1 auto;
			min-height: 0;
			padding: 14px 14px 0;
		}

		.tree-edit-body :global(form) {
			flex: 1 1 auto;
			min-height: 0;
		}

		.tree-edit-body :global(input),
		.tree-edit-body :global(.species-input .input-wrap),
		.state-chip {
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
