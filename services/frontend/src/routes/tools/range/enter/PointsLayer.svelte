<script lang="ts">
	import { Marker } from 'svelte-maplibre';
	import { PointsLayerLogic } from './PointsLayer.svelte.ts';
	import type { ILatLng } from '$lib/types';
	import type { ITriangulatedTree } from '../store.svelte';
	import { rangeStore } from '../store.svelte';

	const {
		trees = [],
		suggestedLocation
	}: {
		trees?: ITriangulatedTree[];
		suggestedLocation?: ILatLng | null;
	} = $props();

	const state = new PointsLayerLogic();
</script>

{#each trees as tree, i}
	{#if state.isValidPoint(tree)}
		{@const isSelected = tree.id === rangeStore.selectedTree}
		<Marker lngLat={[tree.lng, tree.lat]}>
			<button
				type="button"
				class="recorded-tree-marker {isSelected ? 'selected' : ''}"
				title="Tree #{i + 1}"
				onclick={() => rangeStore.setSelectedTree(tree.id)}
			>
				<span>{i + 1}</span>
			</button>
		</Marker>
	{/if}
{/each}

{#if state.isValidPoint(suggestedLocation)}
	<Marker lngLat={[suggestedLocation.lng, suggestedLocation.lat]}>
		<div class="suggested-tree-marker" title="Suggested Tree Location"></div>
	</Marker>
{/if}

<style>
	.suggested-tree-marker {
		width: 22px;
		height: 22px;
		background-color: var(--green-8);
		border: 3px solid var(--gray-0);
		border-radius: 50%;
		box-shadow: var(--shadow-2);
	}

	.recorded-tree-marker {
		width: 28px;
		height: 28px;
		background-color: var(--green-9);
		color: var(--gray-0);
		border: 2px solid var(--gray-0);
		border-radius: 50%;
		display: flex;
		align-items: center;
		justify-content: center;
		font-size: var(--text-xs);
		font-weight: bold;
		box-shadow: var(--shadow-2);
		cursor: pointer;
		padding: 0;
		transition:
			transform 0.2s,
			box-shadow 0.2s;

		&:hover {
			transform: scale(1.1);
		}

		&.selected {
			background-color: var(--red-7);
			border: 3px solid var(--yellow-4);
			box-shadow: 0 0 8px color-mix(in srgb, var(--red-7) 80%, transparent);
		}
	}
</style>
