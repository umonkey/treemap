<script lang="ts">
	import { getContext } from 'svelte';
	import LikeButton from '$lib/components/LikeButton.svelte';
	import { handleShareTree } from '$lib/hooks/shareTree';
	import DotsIcon from '$lib/icons/DotsIcon.svelte';
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import MoveIcon from '$lib/icons/MoveIcon.svelte';
	import PaperPlaneIcon from '$lib/icons/PaperPlaneIcon.svelte';
	import ReplaceIcon from '$lib/icons/ReplaceIcon.svelte';
	import SearchIcon from '$lib/icons/SearchIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import DetailsTable from './components/DetailsTable.svelte';
	import Properties from './components/Properties.svelte';
	import { TREE_CONTEXT_KEY, type TreeLayoutState } from './layout.svelte.ts';

	import '$lib/styles/variables.css';

	let moreOpen = $state(false);

	const layoutState = getContext<TreeLayoutState>(TREE_CONTEXT_KEY);

	const osmId = $derived.by(() => {
		const value = layoutState.tree?.tags?.find((tag) => tag.key === 'osm:id')?.value;
		const parsed = Number(value);
		return Number.isSafeInteger(parsed) && parsed > 0 ? parsed : null;
	});
</script>

{#if layoutState.tree}
	{@const tree = layoutState.tree}

	<div class="detail-actions">
		<div class="detail-actions-primary">
			<LikeButton entityType="tree" entityId={tree.id} />
			<button type="button" class="action-btn" onclick={() => handleShareTree(tree.id)}>
				<span class="btn-icon"><PaperPlaneIcon /></span>
				<span>{locale.actionShare()}</span>
			</button>
			<a class="action-btn" href={routes.treeEdit(tree.id)}>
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
		</div>
		{#if moreOpen}
			<div id="detail-actions-more" class="detail-actions-more">
				{#if osmId}
					<a
						class="action-btn"
						href={`https://www.openstreetmap.org/node/${osmId}`}
						target="_blank"
						rel="noopener noreferrer"
					>
						<span class="btn-icon"><SearchIcon /></span>
						<span>{locale.actionOsm()}</span>
					</a>
				{/if}
				<a class="action-btn" href={routes.treeMove(tree.id)}>
					<span class="btn-icon"><MoveIcon /></span>
					<span>{locale.actionMove()}</span>
				</a>
				<a class="action-btn" href={routes.treeReplace(tree.id)}>
					<span class="btn-icon"><ReplaceIcon /></span>
					<span>{locale.actionReplace()}</span>
				</a>
			</div>
		{/if}
	</div>

	<Properties {tree} />

	<DetailsTable {tree} />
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

		&:hover {
			background: var(--surface-hover);
			border-color: var(--border-strong);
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

	.action-btn:hover .btn-icon,
	.more-btn[aria-expanded='true'] .btn-icon {
		color: inherit;
	}
</style>
