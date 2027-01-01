<script lang="ts">
	import { page } from '$app/state';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { getLanguageCode } from '$lib/locale';
	import { isActiveTool, toolGroupOrder, tools, type Tool, type ToolGroup } from './tools';
	import { locale as toolsLocale } from './tools.lang';

	const { onSelect, grouped = false }: { onSelect: () => void; grouped?: boolean } = $props();

	const lang = $derived(getLanguageCode());

	const visibleTools = $derived(
		tools.filter((tool) => !tool.permission || authStore.hasPermission(tool.permission))
	);

	const groups = $derived(
		toolGroupOrder
			.map((id) => ({
				id,
				title: groupTitle(id),
				tools: visibleTools.filter((tool) => tool.group === id)
			}))
			.filter((group) => group.tools.length > 0)
	);

	const groupTitle = (group: ToolGroup): string => {
		switch (group) {
			case 'fieldData':
				return toolsLocale.fieldData();
			case 'insightsLibrary':
				return toolsLocale.insightsLibrary();
			case 'system':
				return toolsLocale.system();
		}
	};

	const isActive = (href: string) => isActiveTool(href, page.url.pathname);
</script>

{#snippet toolLink(tool: Tool)}
	{@const Icon = tool.icon}
	<a href={tool.href} class:active={isActive(tool.href)} onclick={onSelect}>
		<span class="icon"><Icon /></span>
		<span class="label" {lang}>{tool.name}</span>
	</a>
{/snippet}

{#if grouped}
	<div class="groups">
		{#each groups as group (group.id)}
			<div class="group">
				<div class="section-title">{group.title}</div>
				<div class="grid compact">
					{#each group.tools as tool (tool.href)}
						{@render toolLink(tool)}
					{/each}
				</div>
			</div>
		{/each}
	</div>
{:else}
	<div class="grid">
		{#each visibleTools as tool (tool.href)}
			{@render toolLink(tool)}
		{/each}
	</div>
{/if}

<style>
	.groups {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.group + .group {
		border-top: 1px solid var(--border);
		padding-top: 10px;
	}

	.section-title {
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.06em;
		color: var(--text-muted);
		margin-bottom: 8px;
	}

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

	.grid.compact {
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 6px;

		a {
			flex-direction: row;
			align-items: center;
			gap: 7px;
			text-align: left;
			padding: 8px 9px;
			border-radius: var(--radius-control);
			background: var(--surface-muted);
			font-size: var(--text-xs);
			font-weight: 600;
			color: var(--text-primary);
			transition: background var(--duration-fast);

			&:hover,
			&.active {
				background: var(--surface-hover);
			}
		}

		.icon {
			width: 14px;
			height: 14px;

			:global(svg) {
				width: 14px;
				height: 14px;
				color: var(--text-secondary);
			}
		}

		.label {
			margin-top: 0;
			font-size: var(--text-xs);
			font-weight: 600;
			line-height: 1.25;
			opacity: 1;
			color: inherit;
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
