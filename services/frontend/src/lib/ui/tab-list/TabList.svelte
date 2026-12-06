<script lang="ts">
	const { items } = $props<{
		items: {
			title: string;
			link: string;
			active?: boolean;
			badge?: string | number;
		}[];
	}>();
</script>

<nav class="tab-list">
	<ul>
		{#each items as item}
			<li class:active={item.active}>
				<a href={item.link}>
					{item.title}
					{#if item.badge}
						<span class="badge">{item.badge}</span>
					{/if}
				</a>
			</li>
		{/each}
	</ul>
</nav>

<style>
	.tab-list {
		border-bottom: solid 1px var(--color-sep);
		font-size: var(--text-sm);
		font-weight: 400;

		ul {
			list-style-type: none;
			margin: 0;
			padding: 0;
			display: flex;
			flex-direction: row;

			li {
				line-height: 30px;
				cursor: pointer;
				color: var(--color-text-muted);
				padding: 0 var(--space-md);

				a {
					display: flex;
					align-items: center;
					gap: var(--space-xs);
					text-decoration: none;
					color: inherit;
					border-bottom: 3px solid transparent;

					&:focus-visible {
						outline: 2px solid var(--color-border-focus);
						outline-offset: -2px;
					}
				}

				&:hover {
					background-color: var(--color-surface-2);
				}

				.badge {
					display: inline-block;
					background-color: var(--color-primary);
					color: var(--color-primary-fg);
					font-size: var(--text-xs);
					font-weight: 600;
					padding: 0 var(--space-xs);
					border-radius: var(--radius-sm);
					line-height: 16px;
					height: 16px;
					min-width: 16px;
					flex-shrink: 0;
					text-align: center;
				}
			}

			li.active {
				a {
					border-bottom-color: var(--color-primary);
					color: var(--color-text);
				}
			}
		}
	}
</style>
