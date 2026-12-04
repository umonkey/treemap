<script lang="ts">
	import HeartIcon from '$lib/icons/HeartIcon.svelte';
	import HeartSolidIcon from '$lib/icons/HeartSolidIcon.svelte';
	import { locale } from '$lib/locale';
	import { isAuthenticated } from '$lib/stores/authStore';
	import { isLiked } from '$lib/stores/likeStore';
	import type { LikeEntityType } from '$lib/types';
	import { LikeButtonState } from './LikeButton.svelte.ts';

	const { entityType, entityId }: { entityType: LikeEntityType; entityId: string } = $props();

	const state = new LikeButtonState();
	const liked = $derived($isLiked(entityType, entityId));

	$effect(() => {
		state.load(entityType, entityId);
	});
</script>

<button
	type="button"
	class="action-btn"
	class:liked
	disabled={!$isAuthenticated || state.pending}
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
		gap: 6px;
		height: 30px;
		padding: 0 10px;
		box-sizing: border-box;
		border-radius: 0.5rem;
		border: 1px solid var(--sep-color);
		background-color: rgba(128, 128, 128, 0.1);
		color: var(--text-color);
		font: inherit;
		font-size: 0.8125rem;
		font-weight: 500;
		text-decoration: none;
		cursor: pointer;

		&:hover:not(:disabled) {
			background-color: rgba(128, 128, 128, 0.2);
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}

		&.liked {
			color: #ff3040;
			border-color: rgba(255, 48, 64, 0.35);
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
