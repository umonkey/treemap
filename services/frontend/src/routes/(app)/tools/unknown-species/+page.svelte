<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import NewTreesListItem from '$lib/components/tree/NewTreesListItem.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { treeStore } from '$lib/stores/treeStore.svelte';
	import { userStore } from '$lib/stores/userStore.svelte';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();
	let query = $state('');

	const filteredIds = $derived.by(() => {
		const q = query.trim().toLowerCase();
		if (!q) return pageState.ids;

		return pageState.ids.filter((id) => {
			const tree = treeStore.get(id);
			if (!tree) return id.toLowerCase().includes(q);

			const user = userStore.get(tree.added_by);
			const haystack = [id, tree.species, tree.address ?? '', user?.name ?? '', tree.notes ?? ''];

			return haystack.some((value) => value.toLowerCase().includes(q));
		});
	});

	$effect(() => {
		pageState.reload();
	});
</script>

<svelte:head>
	<title>Guess Unknown Species — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="unknown-title">Guess Unknown Species</h2>
	{#if !pageState.loading && !pageState.error}
		<span class="unknown-count">{filteredIds.length}</span>
	{/if}
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={620}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<AuthWrapper permission="tree:create">
		<div class="unknown-modal">
			<div class="unknown-toolbar">
				<input
					class="unknown-search"
					type="search"
					placeholder="Filter by species, address, or tree id…"
					aria-label="Filter trees"
					autocomplete="off"
					bind:value={query}
				/>
			</div>

			<div class="unknown-intro">
				Trees with an unidentified or questionable species, ready for correction.
			</div>

			<div class="unknown-list">
				{#if pageState.loading}
					<div class="unknown-state" aria-busy="true">Loading…</div>
				{:else if pageState.error}
					<div class="unknown-state error" role="alert">{pageState.error.description}</div>
				{:else if pageState.ids.length === 0}
					<div class="unknown-empty">There are no wrongly identified species, all good.</div>
				{:else if filteredIds.length === 0}
					<div class="unknown-empty">No matching trees.</div>
				{:else}
					{#each filteredIds as id (id)}
						<NewTreesListItem {id} />
					{/each}
				{/if}
			</div>
		</div>
	</AuthWrapper>
</MapPanel>

<style>
	.unknown-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.unknown-count {
		display: inline-flex;
		align-items: center;
		padding: 1px 7px;
		border-radius: var(--radius-full);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.unknown-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.unknown-toolbar {
		flex: 0 0 auto;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
	}

	.unknown-search {
		flex: 1 1 auto;
		min-width: 0;
		height: 34px;
		padding: 0 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		outline: none;
	}

	.unknown-search:focus {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.unknown-search::placeholder {
		color: var(--text-muted);
	}

	.unknown-intro {
		flex: 0 0 auto;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.unknown-list {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 12px 16px;
	}

	.unknown-list :global(.tree) {
		margin-bottom: 0;
		padding: 10px 0;
		border-bottom: 1px solid var(--border);
	}

	.unknown-list :global(.tree:last-child) {
		border-bottom: 0;
	}

	.unknown-state,
	.unknown-empty {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.unknown-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.unknown-toolbar,
		.unknown-intro {
			padding: 10px 14px;
		}

		.unknown-list {
			padding: 8px 14px calc(12px + env(safe-area-inset-bottom));
		}
	}
</style>
