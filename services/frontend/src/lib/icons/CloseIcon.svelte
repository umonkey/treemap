<script lang="ts">
	const { width = '100%', height = '100%' } = $props<{
		width?: string;
		height?: string;
	}>();
</script>

<svg
	{width}
	{height}
	data-slot="icon"
	aria-hidden="true"
	fill="none"
	stroke-width="2.2"
	stroke="currentColor"
	viewBox="0 0 24 24"
	xmlns="http://www.w3.org/2000/svg"
>
	<path d="M18 6 6 18M6 6l12 12" stroke-linecap="round"></path>
</svg>
