<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { userStore } from '$lib/stores/userStore.svelte';
	import type { IComment } from '$lib/types';
	import { formatDate } from '$lib/utils/strings';
	import { locale as commentsLocale } from './comments.lang';

	const { comment, showEntityLink = false }: { comment: IComment; showEntityLink?: boolean } =
		$props();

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

	const user = $derived(comment.added_by ? userStore.get(comment.added_by) : undefined);
	const date = $derived(formatDate(comment.added_at));
	const relativeDate = $derived(formatRelativeDate(comment.added_at));

	const entityUrl = $derived.by(() => {
		if (comment.entity_type === 'tree') {
			return routes.treeDetails(comment.entity_id);
		}

		if (comment.entity_type === 'water') {
			return routes.waterDetails(comment.entity_id);
		}

		return undefined;
	});
</script>

<div class="comment">
	<p class="message">{comment.message}</p>
	<div class="meta">
		<span class="author">
			{#if showEntityLink}
				{#if entityUrl}
					<a class="entity-link" href={entityUrl}>{comment.entity_id}</a>
				{:else}
					{comment.entity_id}
				{/if}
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

	.entity-link,
	.entity-link:hover,
	.entity-link:visited,
	.entity-link:focus,
	.entity-link:active,
	.author-link,
	.author-link:hover,
	.author-link:visited,
	.author-link:focus,
	.author-link:active {
		color: inherit;
		text-decoration: none;
	}
</style>
