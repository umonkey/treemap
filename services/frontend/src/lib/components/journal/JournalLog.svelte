<script lang="ts">
	import { untrack } from 'svelte';
	import InfiniteScroll from '$lib/components/layout/InfiniteScroll.svelte';
	import { routes } from '$lib/routes';
	import type { JournalEntityType } from '$lib/types';
	import { format } from './hooks';
	import { JournalLogState } from './JournalLog.svelte.ts';
	import { locale } from './lang';

	const {
		entityType,
		entityId
	}: {
		entityType: JournalEntityType;
		entityId: string;
	} = $props();

	const componentState = new JournalLogState();
	const groups = $derived(format(componentState.changes));

	$effect(() => {
		return untrack(() => componentState.init());
	});

	$effect(() => {
		if (entityType && entityId) {
			untrack(() => {
				void componentState.reload(entityType, entityId);
			});
		}
	});
</script>

{#if componentState.error && componentState.changes.length === 0}
	<p>{locale.errorLoading(componentState.error.description)}</p>
{:else if !componentState.loading && groups.length === 0}
	<p>{locale.noChangeHistory()}</p>
{:else}
	<div class="change-list">
		<InfiniteScroll
			onLoadMore={() => componentState.loadMore()}
			enabled={!componentState.loading && componentState.hasMore}
		>
			{#each groups as group, i (`${group.date}-${group.userId}`)}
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
									{#if line.emphasis}
										<em>{line.emphasis}</em>
									{/if}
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
							{#if group.userId}
								<a href={routes.userDetails(group.userId)}>{group.userName}</a> · {group.date}
							{:else}
								{group.userName} · {group.date}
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

	.attribution a,
	.attribution a:hover,
	.attribution a:visited,
	.attribution a:focus,
	.attribution a:active {
		color: inherit;
		text-decoration: none;
	}
</style>
