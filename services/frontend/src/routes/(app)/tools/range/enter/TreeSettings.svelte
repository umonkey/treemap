<script lang="ts">
	import { TreeSettingsState } from './TreeSettings.svelte.ts';
	import { lang } from './enterLang';

	const state = new TreeSettingsState();
</script>

{#if state.selectedTreeId && state.selectedTree}
	<div class="tree-settings">
		<span class="info">Tree #{state.selectedIndex + 1}</span>
		<div class="actions">
			<button type="button" class="tree-btn" onclick={state.remove}>{lang.removeTree}</button>
			<button type="button" class="tree-btn primary" onclick={state.keep}>{lang.keep}</button>
		</div>
	</div>
{/if}

<style>
	.tree-settings {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 10px 12px;
		background: var(--surface-muted);
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		gap: 12px;
	}

	.info {
		font-size: var(--text-xs);
		font-weight: 600;
		font-family: var(--font-mono);
		color: var(--text-primary);
	}

	.actions {
		display: flex;
		gap: 8px;
	}

	.tree-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 32px;
		padding: 0 12px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-xs);
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
	}

	.tree-btn:hover {
		background: var(--surface-hover);
	}

	.tree-btn.primary {
		border-color: transparent;
		background: var(--accent);
		color: var(--text-inverse);
	}

	.tree-btn.primary:hover {
		background: var(--accent-hover);
	}

	.tree-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}
</style>
