<script lang="ts">
	import { GeoJSON, LineLayer, Marker } from 'svelte-maplibre';
	import { componentState } from './NearestTree.svelte.ts';

	const {
		distance = 100,
		label = true,
		count = 2
	}: {
		distance?: number;
		label?: boolean;
		count?: number;
	} = $props();

	$effect(() => {
		componentState.maxDistance = distance;
	});

	$effect(() => {
		componentState.count = count;
	});
</script>

{#each componentState.nearestTrees as tree (tree.poi.url)}
	<GeoJSON data={tree.line}>
		<LineLayer
			layout={{ 'line-cap': 'round', 'line-join': 'round' }}
			paint={{
				'line-color': '#888888',
				'line-width': 2,
				'line-dasharray': [2, 2]
			}}
		/>
	</GeoJSON>

	{#if label}
		<Marker lngLat={tree.midpoint}>
			<div class="distance-label">
				{tree.distance.toFixed(1)}m
			</div>
		</Marker>
	{/if}
{/each}

<style>
	.distance-label {
		background: var(--color-surface-1);
		color: var(--color-text);
		padding: var(--space-2xs) var(--space-xs);
		border-radius: var(--radius-md);
		font-size: var(--text-xs);
		box-shadow: var(--shadow-sm);
		pointer-events: none;
		white-space: nowrap;
	}
</style>
