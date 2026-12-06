<script lang="ts">
	import Icon from '$lib/icons/LocationIcon.svelte';
	import { Control } from 'svelte-maplibre';
	import { componentState } from './LocateButton.svelte.ts';
</script>

<Control position="top-left">
	<div class="maplibregl-ctrl-group" class:active={componentState.isTracking}>
		<button type="button" onclick={componentState.handleLocate} title="Locate me">
			<Icon />
		</button>
	</div>
</Control>

<style>
	button {
		padding: var(--space-xs);
		color: var(--gray-12);
	}

	.active {
		background-color: color-mix(in srgb, var(--color-primary) 50%, transparent);
	}
</style>
