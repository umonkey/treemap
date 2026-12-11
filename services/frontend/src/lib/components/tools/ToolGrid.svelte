<script lang="ts">
	import { page } from '$app/state';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { getLanguageCode } from '$lib/locale';
	import { isActiveTool, tools } from './tools';

	const { onSelect }: { onSelect: () => void } = $props();

	const lang = $derived(getLanguageCode());

	const visibleTools = $derived(
		tools.filter((tool) => !tool.permission || authStore.hasPermission(tool.permission))
	);

	const isActive = (href: string) => isActiveTool(href, page.url.pathname);
</script>

<div class="grid">
	{#each visibleTools as tool}
		{@const Icon = tool.icon}
		<a href={tool.href} class:active={isActive(tool.href)} onclick={onSelect}>
			<span class="icon"><Icon /></span>
			<span class="label" {lang}>{tool.name}</span>
		</a>
	{/each}
</div>

<style>
	.grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: var(--space-sm);
		align-content: start;

		a {
			display: flex;
			flex-direction: column;
			align-items: center;
			gap: var(--space-xs);

			min-width: 0;
			color: inherit;
			text-decoration: none;
			text-align: center;
			padding: var(--space-sm) var(--space-xs);
			border-radius: var(--radius-md);
			cursor: pointer;

			&:hover,
			&.active {
				background-color: var(--color-sep);
			}
		}

		.icon {
			flex: 0 0 auto;
			height: 32px;
			width: 32px;
			position: relative;

			:global(svg) {
				height: 32px;
				width: 32px;
			}
		}

		.label {
			flex: 0 0 auto;
			max-width: 100%;
			min-width: 0;
			font-size: var(--text-xs);
			line-height: 1.2;
			margin-top: var(--space-sm);
			opacity: 0.75;

			display: -webkit-box;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			overflow: hidden;
			overflow-wrap: break-word;
			hyphens: auto;
		}
	}
</style>
