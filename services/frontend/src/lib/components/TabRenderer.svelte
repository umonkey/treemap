<script lang="ts">
	import type { Component } from 'svelte';

	const {
		active,
		tabs,
		replaceState = false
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
	} = $props();
</script>

<nav class="tabs">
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
		border-top: solid 1px var(--sep-color);
		border-bottom: solid 1px var(--sep-color);
		font-size: 10px;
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
				color: var(--text-color-inactive);

				a {
					display: flex;
					flex-direction: column;
					align-items: center;
					justify-content: center;
					gap: 4px;
					height: 50px;
					padding: 0 4px;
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
					background-color: rgba(128, 128, 128, 0.2);
					color: rgba(128, 128, 128, 0.9);
					font-size: 10px;
					font-weight: 600;
					padding: 0 4px;
					border-radius: 5px;
					line-height: 14px;
					height: 14px;
					min-width: 14px;
					text-align: center;
				}

				&:hover {
					background-color: var(--tab-hover-color);
				}
			}

			li.active {
				background-color: rgba(16, 185, 129, 0.16);

				a {
					border-bottom-color: var(--tab-color);
					color: var(--text-color);
				}
			}
		}
	}
</style>
