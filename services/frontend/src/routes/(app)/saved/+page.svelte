<script lang="ts">
	import { untrack } from 'svelte';
	import InfiniteScroll from '$lib/components/layout/InfiniteScroll.svelte';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import { locale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import '$lib/styles/data-feed.css';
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
	<title>{locale.sideSaved()} — {locale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="bookmarks-title">{locale.savedTitle()}</h2>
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
	<div class="bookmarks-body">
		<div class="updates-feed-wrap">
			{#if pageState.loading && pageState.tiles.length === 0}
				<p class="updates-message">Loading saved trees...</p>
			{:else if pageState.statusCode === 401}
				<div class="signed-out">
					<p>{locale.profileSignInPrompt()}</p>
					<SignInButton />
				</div>
			{:else if pageState.error}
				<p class="updates-message">Error loading saved trees.</p>
			{:else if pageState.tiles.length === 0}
				<p class="updates-message">You haven't saved any trees yet.</p>
			{:else}
				<ul class="updates-list">
					{#each pageState.tiles as tile (tile.id)}
						<li class="update-item bookmark-item">
							<span class="update-dot" data-state={tile.state}></span>
							<a class="update-main bookmark-link" href={tile.link}>
								<div class="update-top">
									<span class="update-species">{tile.species}</span>
									<span class="update-time">{tile.details}</span>
								</div>
								{#if tile.note}
									<div class="update-change">{tile.note}</div>
								{/if}
								<div class="update-meta">{tile.address ?? locale.addressUnknown()}</div>
							</a>
							<button
								type="button"
								class="bookmark-remove-btn"
								aria-label={`Remove ${tile.species} bookmark`}
								disabled={pageState.removing !== null}
								onclick={() => pageState.remove(tile.id)}
							>
								<CloseIcon width="13" height="13" />
							</button>
						</li>
					{/each}
				</ul>

				<InfiniteScroll
					onLoadMore={pageState.handleLoadMore}
					enabled={!pageState.loading && pageState.hasMore}
				/>
			{/if}
		</div>
	</div>
</MapPanel>

<style>
	.bookmarks-body {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.updates-feed-wrap {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 0 16px 16px;
	}

	.bookmarks-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.signed-out {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--space-md);
		text-align: center;
		padding: var(--space-xl) 0;
	}

	.signed-out p {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-secondary);
	}

	@media screen and (max-width: 767px) {
		.updates-feed-wrap {
			padding: 0 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
