<script lang="ts">
	import { untrack } from 'svelte';
	import FALLBACK from '$lib/assets/tree.jpg';
	import InfiniteScroll from '$lib/components/layout/InfiniteScroll.svelte';
	import ImageViewer from '$lib/components/photos/ImageViewer.svelte';
	import { locale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import LazyImage from '$lib/ui/lazy-image/LazyImage.svelte';
	import { PageState } from './page.svelte.ts';

	const pageState = new PageState();

	const isEmpty = $derived(!pageState.error && !pageState.loading && pageState.slides.length === 0);
	const canRead = $derived(authStore.hasPermission('photo:read'));

	$effect(() => {
		if (canRead) {
			untrack(() => pageState.load());
		}

		return () => {
			untrack(() => pageState.reset());
		};
	});

	$effect(() => pageState.watchHash());
</script>

<svelte:head>
	<title>{locale.tabPhotos()} — {locale.appTitle()}</title>
</svelte:head>

{#if !authStore.hasPermission('photo:read')}
	<p>{locale.photoReadDenied()}</p>
{:else if pageState.error && pageState.slides.length === 0}
	<p>{locale.photosError()}</p>
{:else if pageState.loading && pageState.slides.length === 0}
	<p>{locale.photosLoading()}</p>
{:else if isEmpty}
	<p>{locale.noPhotosUploaded()}</p>
{:else}
	<div class="tiles">
		<InfiniteScroll
			onLoadMore={pageState.handleLoadMore}
			enabled={!pageState.loading && pageState.hasMore}
		>
			{#each pageState.slides as item (item.id)}
				<button type="button" class="tile" onclick={() => pageState.openViewer(item)}>
					<LazyImage src={item.small} fallback={FALLBACK} alt={item.label || locale.tabPhotos()} />

					{#if item.label}
						<span class="badge">{item.label}</span>
					{/if}
				</button>
			{/each}
		</InfiniteScroll>
	</div>

	{#if pageState.selected}
		<ImageViewer
			item={pageState.selected}
			slides={pageState.slides}
			onClose={pageState.closeViewer}
			onSelect={pageState.selectViewer}
		/>
	{/if}
{/if}

<style>
	.tiles {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 1px;
		margin-inline: calc(-1 * var(--space-sm));

		.tile {
			position: relative;
			display: block;
			aspect-ratio: 1/1;
			padding: 0;
			border: none;
			background: none;
			font: inherit;
			color: inherit;
			cursor: pointer;
			overflow: hidden;

			:global(img) {
				width: 100%;
				aspect-ratio: 1/1;
				object-position: center;
				object-fit: cover;
			}
		}

		.badge {
			position: absolute;
			bottom: 4px;
			left: 4px;
			padding: var(--space-2xs) var(--space-xs);
			border-radius: var(--radius-sm);
			background-color: var(--color-scrim);
			color: var(--color-primary-fg);
			font-size: var(--text-xs);
			line-height: 1.2;
		}
	}
</style>
