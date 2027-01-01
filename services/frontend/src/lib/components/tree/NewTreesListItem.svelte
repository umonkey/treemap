<script lang="ts">
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { treeStore } from '$lib/stores/treeStore.svelte';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { formatDate } from '$lib/utils/strings';
	import { formatSpecies } from '$lib/utils/trees';
	import LazyTreeThumbnail from '$lib/components/LazyTreeThumbnail.svelte';

	const {
		id,
		extra = undefined
	}: {
		id: string;
		extra?: string | undefined;
	} = $props();

	const tree = $derived(treeStore.get(id));
	const user = $derived(tree ? userStore.get(tree.added_by) : undefined);
	const date = $derived(tree ? formatDate(tree.added_at) : '');
</script>

{#if tree}
	<div class="tree">
		<a
			href={routes.treeDetails(tree.id)}
			class="thumbnail"
			aria-label={formatSpecies(tree.species)}
		>
			<LazyTreeThumbnail {tree} />
		</a>

		<div class="details">
			<a href={routes.treeDetails(tree.id)} class="species">{formatSpecies(tree.species)}</a>
			<div class="address">
				{#if tree.address}{tree.address}{:else}{locale.addressUnknown()}{/if}
			</div>
			<div class="added">
				{date} &middot; {#if user}{user.name}{:else}{locale.userUnknown()}{/if}
			</div>
		</div>

		{#if extra}
			<div class="extra">{extra}</div>
		{/if}
	</div>
{/if}

<style>
	.tree {
		display: flex;
		flex-direction: row;
		align-items: center;
		gap: 12px;
		min-width: 0;
	}

	.thumbnail {
		flex: 0 0 56px;
		width: 56px;
		height: 56px;
		border-radius: var(--radius-control);
		overflow: hidden;
		border: 1px solid var(--border);
		background: var(--surface-muted);
		display: block;
	}

	.details {
		flex: 1 1 auto;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
		line-height: 1.4;
	}

	.species {
		color: var(--text-primary);
		font-size: var(--text-sm);
		font-weight: 600;
		font-style: italic;
		text-decoration: none;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.species:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.address {
		color: var(--text-secondary);
		font-size: var(--text-xs);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.added {
		color: var(--text-muted);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.extra {
		flex: 0 0 auto;
	}
</style>
