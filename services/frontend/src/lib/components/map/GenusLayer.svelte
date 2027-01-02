<script lang="ts">
	import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
	import { resolveCssColor } from '$lib/utils/cssColor';
	import type { SymbolLayerSpecification } from 'maplibre-gl';
	import { SymbolLayer } from 'svelte-maplibre';

	const layout: SymbolLayerSpecification['layout'] = {
		'text-field': ['get', 'genus'],
		'text-font': ['Noto Sans Regular'],
		'text-size': ['interpolate', ['linear'], ['zoom'], 18, 11, 22, 16],
		'text-anchor': 'left',
		'text-offset': [1.2, 0]
	};

	const paint = $derived<SymbolLayerSpecification['paint']>({
		'text-color': resolveCssColor('--map-genus-label-color'),
		'text-halo-color': resolveCssColor('--map-genus-label-halo'),
		'text-halo-width': 1.5
	});
</script>

{#if mapLayerStore.genus}
	<SymbolLayer id="tree-genus" minzoom={18} filter={['has', 'genus']} {layout} {paint} />
{/if}
