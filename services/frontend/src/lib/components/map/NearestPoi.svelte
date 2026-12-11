<script lang="ts">
	import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
	import { GeoJSON, LineLayer, getMapContext } from 'svelte-maplibre';
	import { NearestPoiLogic } from './NearestPoi.svelte.ts';

	// Snap distance in metres from the map centre. Intentionally small so an ordinary
	// pan does not snap to a POI; sticky points should need deliberate centring.
	const { distance = 1, zoom = 0 }: { distance?: number; zoom?: number } = $props();

	const componentState = new NearestPoiLogic();
	const mapContext = getMapContext();

	$effect(() => {
		componentState.maxDistance = distance;
	});

	$effect(() => {
		componentState.zoom = zoom;
	});

	$effect(() => {
		const map = mapContext.map;
		if (map) {
			componentState.mount(map);
			return () => {
				componentState.unmount();
			};
		}
	});
</script>

{#if mapLayerStore.stickyPoints && componentState.visible && componentState.moving}
	{#each componentState.links as link (link.poi.url)}
		<GeoJSON data={link.line}>
			<LineLayer
				layout={{ 'line-cap': 'round', 'line-join': 'round' }}
				paint={{
					'line-color': '#888888',
					'line-width': 2,
					'line-dasharray': [2, 2]
				}}
			/>
		</GeoJSON>
	{/each}
{/if}
