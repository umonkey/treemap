<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import { getUser } from '$lib/stores/userStore';
	import type { IComment } from '$lib/types';
	import { formatDate } from '$lib/utils/strings';
	import { locale as commentsLocale } from './comments.lang';

	const { comment }: { comment: IComment } = $props();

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
			{#if comment.added_by === null}
				{appLocale.commentSystem()}
			{:else if user}
				{user.name}
			{:else}
				{appLocale.userUnknown()}
			{/if}
		</span>
		<span class="date" title={date}>{relativeDate}</span>
	</div>
</div>

<style>
	.comment {
		border: 1px solid var(--sep-color);
		border-radius: 0.5rem;
		padding: var(--gap);
		display: flex;
		flex-direction: column;
		gap: calc(var(--gap) / 2);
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
		gap: var(--gap);
		font-size: 0.8em;
		opacity: 0.7;
	}
</style>
