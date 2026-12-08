<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import type { CommentEntityType } from '$lib/types';
	import Comment from '$lib/components/comments/Comment.svelte';
	import CommentForm from '$lib/components/comments/CommentForm.svelte';
	import { CommentThreadState } from '$lib/components/comments/CommentThread.svelte.ts';

	const {
		entityType,
		entityId,
		emptyMessage,
		onSubmitted
	}: {
		entityType: CommentEntityType;
		entityId: string;
		emptyMessage?: string;
		onSubmitted?: () => void;
	} = $props();

	const state = new CommentThreadState();

	$effect(() => {
		state.reload(entityType, entityId);
	});

	const handleSubmitted = () => {
		state.load();
		onSubmitted?.();
	};
</script>

<div class="thread">
	<CommentForm {entityType} {entityId} onSubmitted={handleSubmitted} />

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
