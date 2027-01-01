<script lang="ts">
	import { MapLibre } from 'svelte-maplibre';
	import 'maplibre-gl/dist/maplibre-gl.css';
	import TreeLayer from '$lib/components/map/TreeLayer.svelte';
	import PointsLayer from '../enter/PointsLayer.svelte';
	import { SubmitMapPreviewState } from './MapPreview.svelte.ts';
	import type { ITriangulatedTree } from '../store.svelte';

	const {
		trees
	}: {
		trees: ITriangulatedTree[];
	} = $props();

	const state = new SubmitMapPreviewState();
</script>

<div class="map-preview-wrapper">
	<MapLibre
		style={state.layer}
		bind:map={state.map}
		class="map"
		center={state.getMapCenter(trees)}
		zoom={14}
		onload={() => state.fitBounds(trees)}
		attributionControl={false}
	>
		<TreeLayer />
		<PointsLayer {trees} />
	</MapLibre>
</div>

<style>
	.map-preview-wrapper {
		width: 100%;
		height: 280px;
		border-radius: var(--radius-control);
		overflow: hidden;
		border: 1px solid var(--border);
		position: relative;
	}

	:global(.map) {
		width: 100%;
		height: 100%;
	}
</style>
