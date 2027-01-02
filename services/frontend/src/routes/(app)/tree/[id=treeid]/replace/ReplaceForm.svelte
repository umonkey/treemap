<script lang="ts">
	/**
	 * This form lets the user fill in details for the new tree,
	 * sends the tree to the API, then reports success to the container.
	 */

	import { locale } from '$lib/locale';
	import { treeStore } from '$lib/stores/treeStore.svelte';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import NotesInput from '$lib/ui/notes-input/NotesInput.svelte';
	import SpeciesInput from '$lib/ui/species-input/SpeciesInput.svelte';
	import YearInput from '$lib/ui/year-input/YearInput.svelte';
	import { editor } from './hooks';

	const { id }: { id: string } = $props();

	const { loading, busy, loadError, saveError, species, currentState, year, notes, save, close } =
		$derived(editor(id));

	const tree = $derived(treeStore.get(id));

	const states = [
		{ id: 'alive', label: locale.stateAlive() },
		{ id: 'dead', label: locale.stateDead() },
		{ id: 'replaced', label: locale.stateReplaced() },
		{ id: 'gone', label: locale.stateGone() },
		{ id: 'error', label: locale.stateError() },
		{ id: 'stump', label: locale.stateStump() }
	];
</script>

{#if $loading}
	<div class="replace-state" aria-busy="true">Loading…</div>
{:else if $loadError}
	<div class="replace-state error" role="alert">{$loadError}</div>
{:else if tree}
	<div class="replace-body">
		<Form onSubmit={save}>
			<AuthWrapper>
				<p class="replace-hint">{locale.replaceHint()}</p>

				<SpeciesInput value={$species} onChange={(value: string) => species.set(value)} />

				<div class="form-field">
					<span class="form-label" id="replaceStateLabel">{locale.stateLabel()}</span>
					<div class="state-chip-grid" role="radiogroup" aria-labelledby="replaceStateLabel">
						{#each states as state (state.id)}
							<button
								type="button"
								class="state-chip"
								class:is-active={$currentState === state.id}
								role="radio"
								aria-checked={$currentState === state.id}
								data-state-val={state.id}
								onclick={() => currentState.set(state.id)}
							>
								<span class="state-chip-dot" data-state={state.id}></span>
								{state.label}
							</button>
						{/each}
					</div>
				</div>

				<YearInput value={$year} onChange={(value: number) => year.set(value)} />

				<NotesInput value={$notes} onChange={(value: string) => notes.set(value)} />

				{#if $saveError}
					<p class="save-error" role="alert">{$saveError}</p>
				{/if}
			</AuthWrapper>

			<div class="form-actions">
				<button type="button" class="form-btn-cancel" disabled={$busy} onclick={close}>
					{locale.editCancel()}
				</button>
				<button type="submit" class="metric-editor-save" disabled={$busy}>
					{locale.editSave()}
				</button>
			</div>
		</Form>
	</div>
{/if}

<style>
	.replace-body {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 14px 16px 16px;
	}

	.replace-body :global(form) {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.replace-body :global(.form-element) {
		gap: 5px;
	}

	.replace-body :global(.form-element > label > span) {
		margin-bottom: 0;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
	}

	.replace-body :global(.form-element .hint) {
		display: none;
	}

	.replace-body :global(input),
	.replace-body :global(textarea) {
		box-sizing: border-box;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		outline: none;
	}

	.replace-body :global(input) {
		height: 36px;
		padding: 0 10px;
	}

	.replace-body :global(textarea) {
		min-height: 84px;
		padding: 8px 10px;
		resize: vertical;
		line-height: 1.4;
	}

	.replace-body :global(input:focus),
	.replace-body :global(textarea:focus) {
		border-color: var(--accent);
	}

	.replace-body :global(.species-input .input-wrap) {
		height: 36px;
		border-color: var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
	}

	.replace-body :global(.species-input .input-wrap:focus-within) {
		border-color: var(--accent);
	}

	.replace-body :global(.species-input .input-wrap input) {
		height: auto;
		padding: 0 10px;
		border: none;
		border-radius: 0;
		background: transparent;
	}

	.replace-body :global(.species-input .clock-btn) {
		padding: 0 10px;
		color: var(--text-muted);
	}

	.replace-hint {
		margin: 0;
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.45;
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

	.replace-state {
		display: flex;
		align-items: center;
		justify-content: center;
		flex: 1 1 auto;
		min-height: 120px;
		padding: 16px;
		color: var(--text-muted);
		font-size: var(--text-xs);
		text-align: center;
	}

	.replace-state.error,
	.save-error {
		color: var(--color-danger);
		font-size: var(--text-xs);
		margin: 0;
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
		.replace-body {
			flex: 1 1 auto;
			min-height: 0;
			padding: 14px 14px 0;
		}

		.replace-body :global(form) {
			flex: 1 1 auto;
			min-height: 0;
		}

		.replace-body :global(input),
		.replace-body :global(.species-input .input-wrap),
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
