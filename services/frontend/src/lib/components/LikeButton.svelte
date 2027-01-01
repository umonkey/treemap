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
		gap: 4px;
		height: 32px;
		padding: 0 5px;
		box-sizing: border-box;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font: inherit;
		font-size: 11px;
		font-weight: 600;
		line-height: 1;
		white-space: nowrap;
		overflow: hidden;
		text-decoration: none;
		cursor: pointer;
		transition:
			background 0.14s var(--ease-standard),
			border-color 0.14s var(--ease-standard),
			color 0.14s var(--ease-standard);

		&:hover:not(:disabled) {
			background: var(--surface-hover);
			border-color: var(--border-strong);
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}

		&.liked {
			background: var(--accent-soft);
			border-color: var(--accent);
			color: var(--accent-text);
		}
	}

	.btn-icon {
		width: 13px;
		height: 13px;
		flex: 0 0 auto;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--text-secondary);

		:global(svg) {
			width: 13px;
			height: 13px;
		}
	}

	.action-btn:hover:not(:disabled) .btn-icon,
	.action-btn.liked .btn-icon {
		color: inherit;
	}
</style>
