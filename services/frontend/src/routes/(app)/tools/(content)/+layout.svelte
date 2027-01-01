<script lang="ts">
	const { children } = $props();
</script>

<div class="tools-layout">
	<div class="content">
		{@render children()}
	</div>
</div>

<style>
	.tools-layout {
		position: fixed;
		inset: 0;
		z-index: var(--z-map);
		overflow-y: auto;
		background-color: var(--color-surface-2);
		box-sizing: border-box;

		.content {
			:global(h1) {
				font-weight: 400;
				font-size: var(--font-size-5);
				margin: var(--space-sm) 0;
				opacity: 0.8;
			}

			:global(h2) {
				font-weight: 400;
				font-size: var(--text-xl);
				margin: var(--space-xl) 0 var(--space-sm);
				opacity: 0.8;
			}
		}
	}

	.content {
		max-width: 800px;
		margin: 0 auto;
		padding: calc(var(--space-sm) + env(safe-area-inset-top)) var(--space-sm)
			calc(var(--space-xl) + env(safe-area-inset-bottom));
	}
</style>
