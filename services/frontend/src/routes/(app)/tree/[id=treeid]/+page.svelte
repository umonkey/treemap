<script lang="ts">
	import { getContext } from 'svelte';
	import LikeButton from '$lib/components/LikeButton.svelte';
	import { handleShareTree } from '$lib/hooks/shareTree';
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import MoveIcon from '$lib/icons/MoveIcon.svelte';
	import PaperPlaneIcon from '$lib/icons/PaperPlaneIcon.svelte';
	import ReplaceIcon from '$lib/icons/ReplaceIcon.svelte';
	import SearchIcon from '$lib/icons/SearchIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import DetailsTable from './components/DetailsTable.svelte';
	import Properties from './components/Properties.svelte';
	import VoiceInputButton from './components/VoiceInputButton.svelte';
	import { TREE_CONTEXT_KEY, type TreeLayoutState } from './layout.svelte.ts';
	import '$lib/styles/variables.css';

	const layoutState = getContext<TreeLayoutState>(TREE_CONTEXT_KEY);

	const osmId = $derived.by(() => {
		const value = layoutState.tree?.tags?.find((tag) => tag.key === 'osm:id')?.value;
		const parsed = Number(value);
		return Number.isSafeInteger(parsed) && parsed > 0 ? parsed : null;
	});
</script>

{#if layoutState.tree}
	{@const tree = layoutState.tree}

	<div class="action-row">
		<LikeButton entityType="tree" entityId={tree.id} />
		<button type="button" class="action-btn" onclick={() => handleShareTree(tree.id)}>
			<span class="btn-icon"><PaperPlaneIcon /></span>
			<span>{locale.actionShare()}</span>
		</button>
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
		{#if authStore.hasPermission('tree:create')}
			<VoiceInputButton
				entityType="tree"
				entityId={tree.id}
				onApplied={() => layoutState.reload(tree.id)}
			/>
		{/if}
	</div>

	<Properties {tree} />

	<DetailsTable {tree} />

	<div class="action-row">
		<a class="action-btn" href={routes.treeEdit(tree.id)}>
			<span class="btn-icon"><EditIcon /></span>
			<span>{locale.actionEdit()}</span>
		</a>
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

		&:hover {
			background-color: var(--action-btn-hover-bg, var(--color-surface-3));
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
