<script lang="ts">
	import type { Component } from 'svelte';

	const {
		active,
		tabs,
		replaceState = false,
		variant = 'default'
	}: {
		active?: string;
		tabs: {
			id: string;
			title: string;
			url: string;
			icon: Component;
			badge?: string | number;
		}[];
		replaceState?: boolean;
		variant?: 'default' | 'text';
	} = $props();
</script>

<nav class="tabs" class:text={variant === 'text'}>
	<ul>
		{#each tabs as tab (tab.id)}
			{@const Icon = tab.icon}
			<li class:active={tab.id === active}>
				<a
					href={tab.url}
					title={tab.title}
					data-sveltekit-replacestate={replaceState ? '' : undefined}
				>
					<span class="icon">
						<Icon />
						{#if tab.badge}
							<span class="badge">{tab.badge}</span>
						{/if}
					</span>
					<span class="label">{tab.title}</span>
				</a>
			</li>
		{/each}
	</ul>
</nav>

<style>
	.tabs {
		width: 100%;
		max-width: 100%;
		border-top: solid 1px var(--color-sep);
		border-bottom: solid 1px var(--color-sep);
		font-size: var(--text-xs);
		font-weight: 400;

		ul {
			list-style-type: none;
			margin: 0;
			padding: 0;
			display: flex;
			flex-direction: row;

			li {
				flex: 1 1 0;
				min-width: 0;
				cursor: pointer;
				color: var(--color-text-muted);

				a {
					display: flex;
					flex-direction: column;
					align-items: center;
					justify-content: center;
					gap: var(--space-xs);
					height: 50px;
					padding: 0 var(--space-xs);
					box-sizing: border-box;
					text-decoration: none;
					color: inherit;
					border-bottom: 3px solid transparent;
				}

				.icon {
					position: relative;
					width: 22px;
					height: 22px;
					flex-shrink: 0;
					display: flex;
					align-items: center;
					justify-content: center;
				}

				.label {
					max-width: 100%;
					overflow: hidden;
					text-overflow: ellipsis;
					white-space: nowrap;
					line-height: 1.2;
					text-align: center;
				}

				.badge {
					position: absolute;
					top: -4px;
					right: -10px;
					display: inline-block;
					background-color: var(--color-surface-3);
					color: var(--color-text-muted);
					font-size: var(--text-xs);
					font-weight: 600;
					padding: 0 var(--space-xs);
					border-radius: var(--radius-md);
					line-height: 14px;
					height: 14px;
					min-width: 14px;
					text-align: center;
				}

				&:hover {
					background-color: var(--color-surface-2);
				}
			}

			li.active {
				background-color: color-mix(in srgb, var(--color-primary) 16%, transparent);

				a {
					border-bottom-color: var(--color-primary);
					color: var(--color-text);
				}
			}
		}
	}
	.tabs.text {
		border-top: 0;
		border-bottom: 1px solid var(--border);
		font-size: 11px;
		font-weight: 600;

		ul {
			gap: 2px;
		}

		li {
			color: var(--text-muted);

			a {
				position: relative;
				flex-direction: row;
				height: auto;
				padding: 5px 2px 6px;
				border-bottom: 0;
				color: inherit;
			}

			.icon {
				display: none;
			}

			&:hover {
				background-color: transparent;

				a {
					color: var(--text-primary);
				}
			}
		}

		li.active {
			background-color: transparent;

			a {
				border-bottom-color: transparent;
				color: var(--accent-text);

				&::after {
					content: '';
					position: absolute;
					left: 4px;
					right: 4px;
					bottom: -1px;
					height: 2px;
					border-radius: 2px 2px 0 0;
					background: var(--accent);
				}
			}
		}
	}
</style>
