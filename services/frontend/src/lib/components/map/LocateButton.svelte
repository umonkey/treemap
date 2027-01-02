<script lang="ts">
	import Icon from '$lib/icons/LocationIcon.svelte';
	import { Control } from 'svelte-maplibre';
	import { componentState } from './LocateButton.svelte.ts';

	const { standalone = false }: { standalone?: boolean } = $props();
</script>

{#snippet trigger()}
	<button
		type="button"
		class:icon-btn={standalone}
		class:active={!standalone && componentState.isTracking}
		class:is-active={standalone && componentState.isTracking}
		onclick={componentState.handleLocate}
		title="Locate me"
		aria-label="Locate me"
	>
		<Icon />
	</button>
{/snippet}

{#if standalone}
	{@render trigger()}
{:else}
	<Control position="top-right">
		<div class="maplibregl-ctrl-group" class:active={componentState.isTracking}>
			{@render trigger()}
		</div>
	</Control>
{/if}

<style>
	button {
		padding: var(--space-xs);
		color: var(--text-primary);
	}

	button.icon-btn {
		width: var(--control-size);
		height: var(--control-size);
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--text-primary);
		display: grid;
		place-items: center;
		cursor: pointer;

		:global(svg) {
			width: 19px;
			height: 19px;
		}
	}

	button.icon-btn:hover {
		background: var(--surface-hover);
	}

	button.icon-btn.is-active {
		color: var(--accent-text);
		background: var(--accent-soft);
	}

	.active {
		background-color: color-mix(in srgb, var(--color-primary) 50%, transparent);
	}
</style>
