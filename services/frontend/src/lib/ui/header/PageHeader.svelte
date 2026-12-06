<script lang="ts">
	const {
		text,
		button
	}: {
		text: string;
		button?: { label: string; link: string };
	} = $props();
</script>

<header class="page-header">
	<h1>{text}</h1>
	{#if button}
		<a href={button.link} role="button" class="outline">{button.label}</a>
	{/if}
</header>

<style>
	.page-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: var(--space-md);
		margin-bottom: var(--space-sm);
	}

	h1 {
		margin: 0;
		font-weight: 400;
		font-size: var(--font-size-5);
		line-height: 1.125;
	}

	[role='button'].outline {
		--background-color: transparent;
		--border-color: var(--color-primary);
		--color: var(--color-primary);

		display: inline-block;
		padding: var(--space-sm) var(--space-md);
		border: 1px solid var(--border-color);
		border-radius: var(--radius-md);
		background-color: var(--background-color);
		color: var(--color);
		text-decoration: none;
		font-size: var(--text-sm);
		line-height: 1.5;
		cursor: pointer;
		transition:
			background-color 0.2s,
			color 0.2s,
			border-color 0.2s;

		&:hover {
			--background-color: var(--color-primary);
			--color: var(--color-primary-fg);
		}

		&:focus-visible {
			outline: 2px solid var(--color-border-focus);
			outline-offset: 2px;
		}
	}
</style>
