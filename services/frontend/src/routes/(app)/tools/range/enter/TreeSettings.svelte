<script lang="ts">
	import Button from '$lib/ui/button/Button.svelte';
	import { TreeSettingsState } from './TreeSettings.svelte.ts';
	import { lang } from './enterLang';

	const state = new TreeSettingsState();
</script>

{#if state.selectedTreeId && state.selectedTree}
	<div class="tree-settings">
		<span class="info">Tree #{state.selectedIndex + 1}</span>
		<div class="actions">
			<Button type="secondary" onClick={state.remove}>{lang.removeTree}</Button>
			<Button onClick={state.keep}>{lang.keep}</Button>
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

	.actions :global(.button) {
		height: 32px;
		padding: 0 var(--space-3);
		font-size: var(--text-xs);
		white-space: nowrap;
	}
</style>
