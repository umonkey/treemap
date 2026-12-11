<script lang="ts">
	import { getContext } from 'svelte';
	import LikeButton from '$lib/components/LikeButton.svelte';
	import { handleShareWater } from '$lib/hooks/shareWater';
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import MoveIcon from '$lib/icons/MoveIcon.svelte';
	import PaperPlaneIcon from '$lib/icons/PaperPlaneIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import WaterSheet from './components/WaterSheet.svelte';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from './layout.svelte.ts';
	import '$lib/styles/variables.css';

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);
</script>

{#if layoutState.source}
	{@const source = layoutState.source}

	<div class="action-row">
		<LikeButton entityType="water" entityId={source.id} />
		<button type="button" class="action-btn" onclick={() => handleShareWater(source.id)}>
			<span class="btn-icon"><PaperPlaneIcon /></span>
			<span>{locale.actionShare()}</span>
		</button>
	</div>

	<WaterSheet {source} />

	<div class="action-row">
		{#if authStore.hasPermission('water:manage')}
			<a class="action-btn" href={routes.waterEdit(source.id)}>
				<span class="btn-icon"><EditIcon /></span>
				<span>{locale.actionEdit()}</span>
			</a>
			<a class="action-btn" href={routes.waterMove(source.id)}>
				<span class="btn-icon"><MoveIcon /></span>
				<span>{locale.actionMove()}</span>
			</a>
		{:else}
			<button type="button" class="action-btn" disabled>
				<span class="btn-icon"><EditIcon /></span>
				<span>{locale.actionEdit()}</span>
			</button>
			<button type="button" class="action-btn" disabled>
				<span class="btn-icon"><MoveIcon /></span>
				<span>{locale.actionMove()}</span>
			</button>
		{/if}
	</div>
{/if}

<style>
	.action-row {
		display: flex;
		flex-direction: row;
		gap: var(--space-md);
	}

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
