<script lang="ts">
	import { TreeSettingsState } from './TreeSettings.svelte.ts';
	import { lang } from './enterLang';
	import Button from '$lib/ui/button/Button.svelte';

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
		padding: var(--space-sm) var(--space-md);
		background: var(--color-surface-2);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		gap: var(--space-md);

		.info {
			font-size: var(--text-sm);
			font-weight: 500;
			font-family: monospace;
		}

		.actions {
			display: flex;
			gap: var(--space-sm);
		}
	}
</style>
