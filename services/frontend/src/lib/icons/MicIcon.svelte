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
	stroke-width="1.5"
	stroke="currentColor"
	viewBox="0 0 24 24"
	xmlns="http://www.w3.org/2000/svg"
>
	<path
		d="M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3Z"
		stroke-linecap="round"
		stroke-linejoin="round"
	></path>
	<path d="M19 10v2a7 7 0 0 1-14 0v-2" stroke-linecap="round" stroke-linejoin="round"></path>
	<path d="M12 19v3" stroke-linecap="round" stroke-linejoin="round"></path>
</svg>
