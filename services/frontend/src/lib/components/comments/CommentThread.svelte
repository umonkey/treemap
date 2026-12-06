<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import type { CommentEntityType } from '$lib/types';
	import Comment from './Comment.svelte';
	import CommentForm from './CommentForm.svelte';
	import { CommentThreadState } from './CommentThread.svelte.ts';

	const {
		entityType,
		entityId,
		emptyMessage
	}: {
		entityType: CommentEntityType;
		entityId: string;
		emptyMessage?: string;
	} = $props();

	const state = new CommentThreadState();

	$effect(() => {
		state.reload(entityType, entityId);
	});
</script>

<div class="thread">
	<CommentForm {entityType} {entityId} onSubmitted={state.load} />

	{#if state.comments.length > 0}
		<div class="comments">
			{#each state.comments as comment (comment.id)}
				<Comment {comment} />
			{/each}
		</div>
	{:else}
		<p>{emptyMessage ?? appLocale.noComments()}</p>
	{/if}
</div>

<style>
	.thread {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
	}

	.comments {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
	}
</style>
