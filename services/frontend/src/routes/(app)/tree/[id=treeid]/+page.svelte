<script lang="ts">
	import { getContext, onMount } from 'svelte';
	import { page } from '$app/state';
	import Observations from '$lib/components/observation/Observations.svelte';
	import { handleShareTree } from '$lib/hooks/shareTree';
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import HeartIcon from '$lib/icons/HeartIcon.svelte';
	import HeartSolidIcon from '$lib/icons/HeartSolidIcon.svelte';
	import MoveIcon from '$lib/icons/MoveIcon.svelte';
	import PaperPlaneIcon from '$lib/icons/PaperPlaneIcon.svelte';
	import ReplaceIcon from '$lib/icons/ReplaceIcon.svelte';
	import SearchIcon from '$lib/icons/SearchIcon.svelte';
	import { like, preloadMeLikes, unlike } from '$lib/likes';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { isLiked } from '$lib/stores/likeStore';
	import DetailsTable from './components/DetailsTable.svelte';
	import Properties from './components/Properties.svelte';
	import { TREE_CONTEXT_KEY, type TreeLayoutState } from './layout.svelte.ts';
	import { TreePageState } from './page.svelte.ts';
	import '$lib/styles/variables.css';

	const layoutState = getContext<TreeLayoutState>(TREE_CONTEXT_KEY);
	const pageState = new TreePageState();

	const id = $derived(page.params.id as string);

	$effect(() => {
		pageState.reload(id);
	});

	onMount(() => {
		preloadMeLikes();
	});

	const isTreeLiked = $derived(layoutState.tree ? $isLiked(layoutState.tree.id) : false);

	const osmId = $derived.by(() => {
		const value = layoutState.tree?.tags?.find((tag) => tag.key === 'osm:id')?.value;
		const parsed = Number(value);
		return Number.isSafeInteger(parsed) && parsed > 0 ? parsed : null;
	});

	const onLike = async () => {
		const tree = layoutState.tree;
		if (!tree) return;

		if (!isTreeLiked) {
			await like(tree.id);
		} else {
			await unlike(tree.id);
		}
	};
</script>

{#if layoutState.tree}
	{@const tree = layoutState.tree}

	<div class="action-row">
		<button type="button" class="action-btn" class:liked={isTreeLiked} onclick={onLike}>
			<span class="btn-icon">
				{#if isTreeLiked}<HeartSolidIcon />{:else}<HeartIcon />{/if}
			</span>
			<span>{locale.actionLike()}</span>
		</button>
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
	</div>

	<Properties {tree} />

	<DetailsTable {tree} />

	{#if pageState.observations}
		<Observations observation={pageState.observations} />
	{/if}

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
		gap: 1rem;
	}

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

		&:hover {
			background-color: rgba(128, 128, 128, 0.2);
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
