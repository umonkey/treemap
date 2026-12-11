<script lang="ts">
	import { routes } from '$lib/routes';
	import { treeStore } from '$lib/stores/treeStore.svelte';
	import { formatSpecies } from '$lib/utils/trees';

	import LazyTreeThumbnail from '$lib/components/LazyTreeThumbnail.svelte';

	const { id }: { id: string } = $props();

	const tree = $derived(treeStore.get(id));
</script>

{#if tree}
	<div class="tree">
		<div class="thumbnail">
			<a href={routes.treeDetails(tree.id)}>
				<LazyTreeThumbnail {tree} />
			</a>
		</div>

		<div class="species">
			<strong>{formatSpecies(tree.species)}</strong>{#if tree.address}
				- {tree.address}{/if}
		</div>
	</div>
{/if}

<style>
	.tree {
		display: flex;
		flex-direction: row;
		gap: var(--space-sm);
		height: 50px;
		padding: var(--space-sm) 0;
		line-height: 50px;
	}

	.thumbnail {
		flex-basis: 50px;

		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: center;
	}

	strong {
		font-weight: 600;
	}
</style>
