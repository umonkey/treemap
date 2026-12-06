<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { getUser } from '$lib/stores/userStore';
	import type { IComment } from '$lib/types';
	import { formatDate } from '$lib/utils/strings';
	import { locale as commentsLocale } from './comments.lang';

	const { comment, showTreeLink = false }: { comment: IComment; showTreeLink?: boolean } = $props();

	const formatRelativeDate = (timestamp: number): string => {
		const diffDays = Math.floor((Date.now() - timestamp * 1000) / 86_400_000);

		if (diffDays <= 0) {
			return commentsLocale.today();
		}

		if (diffDays === 1) {
			return commentsLocale.yesterday();
		}

		return commentsLocale.daysAgo(diffDays);
	};

	const user = $derived(comment.added_by ? $getUser(comment.added_by) : undefined);
	const date = $derived(formatDate(comment.added_at));
	const relativeDate = $derived(formatRelativeDate(comment.added_at));
</script>

<div class="comment">
	<p class="message">{comment.message}</p>
	<div class="meta">
		<span class="author">
			{#if showTreeLink}
				<a class="tree-link" href={routes.treeDetails(comment.entity_id)}>{comment.entity_id}</a>
			{:else if comment.added_by === null}
				{appLocale.commentSystem()}
			{:else}
				<a class="author-link" href={routes.userDetails(comment.added_by)}>
					{user ? user.name : appLocale.userUnknown()}
				</a>
			{/if}
		</span>
		<span class="date" title={date}>{relativeDate}</span>
	</div>
</div>

<style>
	.comment {
		border: 1px solid var(--color-sep);
		border-radius: var(--radius-md);
		padding: var(--space-sm);
		display: flex;
		flex-direction: column;
		gap: var(--space-xs);
	}

	.message {
		margin: 0;
		white-space: pre-wrap;
		overflow-wrap: break-word;
	}

	.meta {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: var(--space-sm);
		font-size: 0.8em;
		opacity: 0.7;
	}

	.tree-link,
	.tree-link:hover,
	.tree-link:visited,
	.tree-link:focus,
	.tree-link:active,
	.author-link,
	.author-link:hover,
	.author-link:visited,
	.author-link:focus,
	.author-link:active {
		color: inherit;
		text-decoration: none;
	}
</style>
