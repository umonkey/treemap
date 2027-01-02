<script lang="ts">
	import { untrack } from 'svelte';
	import InfiniteScroll from '$lib/components/layout/InfiniteScroll.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import { locale } from '$lib/locale';
	import { formatState } from '$lib/utils/trees';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		untrack(() => pageState.load());

		return () => {
			untrack(() => pageState.reset());
		};
	});
</script>

<svelte:head>
	<title>{locale.sideUpdates()} — {locale.appTitle()}</title>
</svelte:head>

{#if pageState.loading && pageState.tiles.length === 0}
	<p class="updates-message">Loading trees...</p>
{:else if pageState.error}
	<p class="updates-message">Error loading trees.</p>
{:else}
	<ul class="updates-list">
		{#each pageState.tiles as tile (tile.id)}
			<li>
				<a class="update-item" href={tile.link}>
					<span class="update-dot" data-state={tile.state}></span>
					<div class="update-main">
						<div class="update-top">
							<span class="update-species">{tile.species}</span>
							<span class="update-time">{tile.updated_at}</span>
						</div>
						<div class="update-change">{formatState(tile.state)} &middot; {tile.details}</div>
						<div class="update-meta">
							{tile.author} &middot; {tile.address ?? locale.addressUnknown()}
						</div>
					</div>
				</a>
			</li>
		{/each}
	</ul>

	<InfiniteScroll
		onLoadMore={pageState.handleLoadMore}
		enabled={!pageState.loading && pageState.hasMore}
	/>

	{#if pageState.hasMore || pageState.loading}
		<div class="updates-footer">
			<span>{pageState.loading ? 'Loading more…' : 'Scroll for more'}</span>
			{#if pageState.hasMore}
				<Button type="secondary" disabled={pageState.loading} onClick={pageState.handleLoadMore}>
					Load more
				</Button>
			{/if}
		</div>
	{/if}
{/if}
