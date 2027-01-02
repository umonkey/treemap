<script lang="ts">
	import { untrack } from 'svelte';
	import FALLBACK from '$lib/assets/tree.jpg';
	import InfiniteScroll from '$lib/components/layout/InfiniteScroll.svelte';
	import ImageViewer from '$lib/components/photos/ImageViewer.svelte';
	import Button from '$lib/ui/button/Button.svelte';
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

	const meta = (author?: string, date?: string) =>
		[author, date].filter((part): part is string => Boolean(part)).join(' · ');
</script>

<svelte:head>
	<title>{locale.tabPhotos()} — {locale.appTitle()}</title>
</svelte:head>

{#if !authStore.hasPermission('photo:read')}
	<p class="updates-message">{locale.photoReadDenied()}</p>
{:else if pageState.error && pageState.slides.length === 0}
	<p class="updates-message">{locale.photosError()}</p>
{:else if pageState.loading && pageState.slides.length === 0}
	<p class="updates-message">{locale.photosLoading()}</p>
{:else if isEmpty}
	<p class="updates-message">{locale.noPhotosUploaded()}</p>
{:else}
	<div class="updates-photos-grid">
		{#each pageState.slides as item (item.id)}
			<button type="button" class="updates-photo-card" onclick={() => pageState.openViewer(item)}>
				<div class="updates-photo-thumb">
					<LazyImage src={item.small} fallback={FALLBACK} alt={item.label || locale.tabPhotos()} />

					{#if item.label}
						<span class="updates-photo-tag">{item.label}</span>
					{/if}
				</div>

				{#if item.subjectLabel}
					<span class="updates-photo-species">{item.subjectLabel}</span>
				{/if}
				<span class="updates-photo-meta">{meta(item.authorName, item.description)}</span>
			</button>
		{/each}
	</div>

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

	{#if pageState.selected}
		<ImageViewer
			item={pageState.selected}
			slides={pageState.slides}
			onClose={pageState.closeViewer}
			onSelect={pageState.selectViewer}
		/>
	{/if}
{/if}
