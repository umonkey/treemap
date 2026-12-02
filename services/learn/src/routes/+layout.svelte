<script lang="ts">
	import '@fontsource-variable/inter';
	import '$lib/app.css';

	const { children } = $props();
</script>

<div class="content">
	{@render children()}
</div>

<style>
	.content {
		min-height: 100dvh;
		max-width: 800px;
		margin: 0 auto;
		padding: var(--gap);
		box-sizing: border-box;
		background-color: var(--background-color);
	}

	.content :global(h1) {
		font-weight: 400;
		font-size: 2rem;
		margin: 0.5rem 0;
		opacity: 0.8;
	}
</style>
