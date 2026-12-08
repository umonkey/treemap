<script lang="ts">
	import { page } from '$app/state';
	import Comment from '$lib/components/comments/Comment.svelte';
	import InfiniteScroll from '$lib/components/layout/InfiniteScroll.svelte';
	import { locale } from '$lib/locale';
	import { UserCommentsPageState } from './page.svelte.ts';

	const pageState = new UserCommentsPageState();
	const id = $derived(page.params.id as string);

	const isEmpty = $derived(
		!pageState.error && !pageState.loading && pageState.comments.length === 0
	);

	$effect(() => {
		if (id) {
			pageState.reload(id);
		}
	});
</script>

{#if pageState.error && pageState.comments.length === 0}
	<p>{pageState.error}</p>
{:else if isEmpty}
	<p class="empty">{locale.noComments()}</p>
{:else}
	<InfiniteScroll
		onLoadMore={() => pageState.loadMore(id)}
		enabled={!pageState.loading && pageState.hasMore}
	>
		<div class="comments">
			{#each pageState.comments as comment (comment.id)}
				<Comment {comment} showEntityLink />
			{/each}
		</div>
	</InfiniteScroll>
{/if}

<style>
	.empty {
		margin: 0;
	}

	.comments {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
	}
</style>
