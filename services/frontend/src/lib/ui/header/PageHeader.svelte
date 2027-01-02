<script lang="ts">
	import Button from '$lib/ui/button/Button.svelte';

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
		<Button type="outline" link={button.link}>{button.label}</Button>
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
		font-size: var(--text-3xl);
		line-height: 1.125;
	}
</style>
