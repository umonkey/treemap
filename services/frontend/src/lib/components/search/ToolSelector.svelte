<script lang="ts">
	import CameraIcon from '$lib/icons/CameraIcon.svelte';
	import CheckListIcon from '$lib/icons/CheckListIcon.svelte';
	import CircumferenceIcon from '$lib/icons/CircumferenceIcon.svelte';
	import DiameterIcon from '$lib/icons/DiameterIcon.svelte';
	import HeightIcon from '$lib/icons/HeightIcon.svelte';
	import ShowIcon from '$lib/icons/ShowIcon.svelte';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';
	import { locale } from './ToolSelector.lang';
	import { ToolSelector } from './ToolSelector.svelte.ts';

	const componentState = new ToolSelector();

	$effect(() => componentState.init());

	const icons = [ShowIcon, HeightIcon, DiameterIcon, CircumferenceIcon, CheckListIcon, CameraIcon];
</script>

<FormElement label={locale.operationMode()} hint={componentState.activeHint}>
	<div class="tool-selector">
		{#each componentState.tools as tool, i}
			{@const Icon = icons[i]}
			<button
				type="button"
				class:active={componentState.activeTool === tool.id}
				onclick={() => componentState.selectTool(tool.id)}
				aria-pressed={componentState.activeTool === tool.id}
				aria-label={tool.label}
				title={tool.label}
			>
				<Icon />
			</button>
		{/each}
	</div>
</FormElement>

<style>
	.tool-selector {
		display: flex;
		width: fit-content;
		margin: 0;
		gap: var(--space-xs);
		padding: var(--space-xs);
		background: var(--color-sep);
		border-radius: var(--radius-round);
		box-shadow: var(--shadow-sm);
		color: var(--color-text);
	}

	.tool-selector button {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		border: none;
		border-radius: var(--radius-round);
		background: transparent;
		color: var(--color-text);
		cursor: pointer;
	}

	.tool-selector button :global(svg) {
		width: 24px;
		height: 24px;
	}

	.tool-selector button.active {
		background-color: var(--color-primary);
		color: var(--color-primary-fg);
	}
</style>
