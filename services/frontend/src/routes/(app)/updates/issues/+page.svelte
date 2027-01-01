<script lang="ts">
	import { locale as commentsLocale } from '$lib/components/comments/comments.lang';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { treeStore } from '$lib/stores/treeStore.svelte';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { formatDate } from '$lib/utils/strings';
	import { formatSpecies } from '$lib/utils/trees';
	import { PageState } from './page.svelte.ts';

	const pageState = new PageState();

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

	$effect(() => {
		pageState.load();
	});
</script>

{#if pageState.loading && pageState.comments.length === 0}
	<p class="updates-message">Loading comments...</p>
{:else if pageState.error}
	<p class="updates-message">Error loading comments.</p>
{:else if pageState.comments.length === 0}
	<p class="updates-message">{locale.updatesIssuesEmpty()}</p>
{:else}
	<ul class="updates-list">
		{#each pageState.comments as comment (comment.id)}
			{@const tree = treeStore.get(comment.entity_id)}
			{@const user = comment.added_by ? userStore.get(comment.added_by) : undefined}
			{@const author =
				comment.added_by === null ? locale.commentSystem() : (user?.name ?? locale.userUnknown())}
			<li class="update-item update-comment-item">
				<div class="update-main">
					<div class="update-comment-head">
						<span class="issue-pill">{author}</span>
						<span class="update-time" title={formatDate(comment.added_at)}
							>{formatRelativeDate(comment.added_at)}</span
						>
					</div>
					<div class="update-change comment-body">{comment.message}</div>
					<div class="update-meta">
						{#if tree}
							<a href={routes.treeDetails(tree.id)}>
								{formatSpecies(tree.species)} &middot; {tree.address ?? locale.addressUnknown()}
							</a>
						{:else}
							{comment.entity_id}
						{/if}
					</div>
				</div>
			</li>
		{/each}
	</ul>
{/if}
