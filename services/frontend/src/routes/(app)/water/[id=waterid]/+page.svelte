<script lang="ts">
	import { getContext } from 'svelte';
	import LikeButton from '$lib/components/LikeButton.svelte';
	import { handleShareWater } from '$lib/hooks/shareWater';
	import DotsIcon from '$lib/icons/DotsIcon.svelte';
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import MoveIcon from '$lib/icons/MoveIcon.svelte';
	import PaperPlaneIcon from '$lib/icons/PaperPlaneIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import WaterSheet from './components/WaterSheet.svelte';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from './layout.svelte.ts';
	import '$lib/styles/variables.css';

	let moreOpen = $state(false);

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);
	const canManage = $derived(authStore.hasPermission('water:manage'));
</script>

{#if layoutState.source}
	{@const source = layoutState.source}

	<div class="detail-actions">
		<div class="detail-actions-primary">
			<LikeButton entityType="water" entityId={source.id} />
			<button type="button" class="action-btn" onclick={() => handleShareWater(source.id)}>
				<span class="btn-icon"><PaperPlaneIcon /></span>
				<span>{locale.actionShare()}</span>
			</button>
			{#if canManage}
				<a class="action-btn" href={routes.waterEdit(source.id)}>
					<span class="btn-icon"><EditIcon /></span>
					<span>{locale.actionEdit()}</span>
				</a>
				<button
					type="button"
					class="action-btn more-btn"
					aria-label={locale.actionMore()}
					title={locale.actionMore()}
					aria-expanded={moreOpen}
					aria-controls="detail-actions-more"
					onclick={() => (moreOpen = !moreOpen)}
				>
					<span class="btn-icon"><DotsIcon /></span>
				</button>
			{:else}
				<button type="button" class="action-btn" disabled>
					<span class="btn-icon"><EditIcon /></span>
					<span>{locale.actionEdit()}</span>
				</button>
				<button type="button" class="action-btn more-btn" disabled aria-label={locale.actionMore()}>
					<span class="btn-icon"><DotsIcon /></span>
				</button>
			{/if}
		</div>
		{#if moreOpen && canManage}
			<div id="detail-actions-more" class="detail-actions-more">
				<a class="action-btn" href={routes.waterMove(source.id)}>
					<span class="btn-icon"><MoveIcon /></span>
					<span>{locale.actionMove()}</span>
				</a>
			</div>
		{/if}
	</div>

	<WaterSheet {source} />
{/if}

<style>
	.detail-actions {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.detail-actions-primary {
		display: grid;
		grid-template-columns: 1fr 1fr 1fr 34px;
		gap: 6px;
	}

	.detail-actions-more {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 6px;
	}

	.action-btn {
		display: flex;
		flex-direction: row;
		align-items: center;
		justify-content: center;
		gap: 4px;
		min-width: 0;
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

		&:focus-visible {
			outline: 2px solid var(--accent);
			outline-offset: 2px;
		}
	}

	.more-btn {
		padding: 0;

		&[aria-expanded='true'] {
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
	.more-btn[aria-expanded='true'] .btn-icon {
		color: inherit;
	}
</style>
