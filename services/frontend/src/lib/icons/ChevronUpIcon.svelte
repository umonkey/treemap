<script lang="ts">
	const { width = '100%', height = '100%' }: { width?: string; height?: string } = $props();
</script>

<svg
	{width}
	{height}
	data-slot="icon"
	aria-hidden="true"
	fill="none"
	stroke-width="1.5"
	stroke="currentColor"
	viewBox="0 0 24 24"
	xmlns="http://www.w3.org/2000/svg"
>
	<path d="m4.5 15.75 7.5-7.5 7.5 7.5" stroke-linecap="round" stroke-linejoin="round"></path>
</svg>
