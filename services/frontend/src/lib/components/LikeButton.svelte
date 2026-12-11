<script lang="ts">
	import HeartIcon from '$lib/icons/HeartIcon.svelte';
	import HeartSolidIcon from '$lib/icons/HeartSolidIcon.svelte';
	import { locale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { likeStore } from '$lib/stores/likeStore.svelte';
	import type { LikeEntityType } from '$lib/types';
	import { LikeButtonState } from './LikeButton.svelte.ts';

	const { entityType, entityId }: { entityType: LikeEntityType; entityId: string } = $props();

	const state = new LikeButtonState();
	const liked = $derived(likeStore.isLiked(entityType, entityId));

	$effect(() => {
		state.load(entityType, entityId);
	});
</script>

<button
	type="button"
	class="action-btn"
	class:liked
	disabled={!authStore.isAuthenticated || state.pending}
	onclick={() => state.toggle(entityType, entityId, liked)}
>
	<span class="btn-icon">
		{#if liked}<HeartSolidIcon />{:else}<HeartIcon />{/if}
	</span>
	<span>{locale.actionLike()}</span>
</button>

<style>
	.action-btn {
		flex: 1 1 0;
		min-width: 0;
		display: flex;
		flex-direction: row;
		align-items: center;
		justify-content: center;
		gap: var(--space-xs);
		height: 30px;
		padding: 0 var(--space-sm);
		box-sizing: border-box;
		border-radius: var(--radius-md);
		border: 1px solid var(--color-sep);
		background-color: var(--action-btn-bg, var(--color-surface-2));
		color: var(--color-text);
		font: inherit;
		font-size: var(--text-xs);
		font-weight: 500;
		text-decoration: none;
		cursor: pointer;

		&:hover:not(:disabled) {
			background-color: var(--action-btn-hover-bg, var(--color-surface-3));
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}

		&.liked {
			color: var(--color-danger);
			border-color: color-mix(in srgb, var(--color-danger) 35%, transparent);
		}
	}

	.btn-icon {
		width: 15px;
		height: 15px;
		flex-shrink: 0;
		display: flex;
		align-items: center;
		justify-content: center;
	}
</style>
