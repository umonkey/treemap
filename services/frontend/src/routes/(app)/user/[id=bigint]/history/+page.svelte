<script lang="ts">
	import { page } from '$app/state';
	import InfiniteScroll from '$lib/components/layout/InfiniteScroll.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { format } from './hooks';
	import { UserHistoryPageState } from './page.svelte.ts';

	const pageState = new UserHistoryPageState();
	const id = $derived(page.params.id as string);

	const groups = $derived(format(pageState.changes));

	$effect(() => {
		if (id) {
			pageState.reload(id);
		}
	});
</script>

{#if pageState.error && pageState.changes.length === 0}
	<p>{pageState.error.description}</p>
{:else if !pageState.loading && groups.length === 0}
	<p>{locale.noChangeHistory()}</p>
{:else}
	<div class="change-list">
		<InfiniteScroll
			onLoadMore={() => pageState.loadMore(id)}
			enabled={!pageState.loading && pageState.hasMore}
		>
			{#each groups as group, i (`${group.date}-${group.entityType}-${group.entityId}`)}
				<div class="commit-item">
					<div class="timeline" aria-hidden="true">
						<div class="marker"></div>
						{#if i < groups.length - 1}
							<div class="line"></div>
						{/if}
					</div>
					<div class="content">
						<div class="lines">
							{#each group.lines as line}
								<div class="line-text">
									{line.text}
									{#if line.link}
										<a
											href={line.link.href}
											target={line.link.external ? '_blank' : undefined}
											rel={line.link.external ? 'noopener noreferrer' : undefined}
											>{line.link.label}</a
										>
									{/if}
								</div>
							{/each}
						</div>
						<div class="attribution">
							{#if group.entityType === 'tree'}
								<a href={routes.treeDetails(group.entityId)}>{locale.treeNumber(group.entityId)}</a>
								· {group.date}
							{:else}
								{`${group.entityType} #${group.entityId} · ${group.date}`}
							{/if}
						</div>
					</div>
				</div>
			{/each}
		</InfiniteScroll>
	</div>
{/if}

<style>
	.change-list {
		display: flex;
		flex-direction: column;
		margin-top: var(--space-md);
	}

	.commit-item {
		display: flex;
		flex-direction: row;
		gap: var(--space-sm);
	}

	.timeline {
		display: flex;
		flex-direction: column;
		align-items: center;
		flex-shrink: 0;
		width: 1rem;
	}

	.marker {
		width: 10px;
		height: 10px;
		border-radius: 50%;
		background-color: var(--color-primary);
		margin-top: var(--space-xs);
		flex-shrink: 0;
	}

	.line {
		width: 2px;
		flex: 1;
		background-color: var(--color-border);
		margin-top: var(--space-xs);
	}

	.content {
		padding-bottom: var(--space-md);
		min-width: 0;
	}

	.commit-item:last-child .content {
		padding-bottom: 0;
	}

	.lines {
		display: flex;
		flex-direction: column;
		gap: var(--space-2xs);
	}

	.attribution {
		font-size: 0.85em;
		opacity: 0.7;
		margin-top: var(--space-xs);
	}

	.attribution a {
		color: inherit;
		text-decoration: none;
	}
</style>
