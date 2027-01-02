<script lang="ts">
	import { page } from '$app/state';
	import InfiniteScroll from '$lib/components/layout/InfiniteScroll.svelte';
	import ImageViewer from '$lib/components/photos/ImageViewer.svelte';
	import { locale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { UserPhotosPageState } from './page.svelte.ts';
	import UploadQueue from './UploadQueue.svelte';

	const pageState = new UserPhotosPageState();
	const id = $derived(page.params.id as string);

	const isEmpty = $derived(!pageState.error && !pageState.loading && pageState.slides.length === 0);

	$effect(() => {
		if (id && authStore.hasPermission('photo:read')) {
			pageState.reload(id);
		}
	});

	$effect(() => pageState.watchHash());

	const handleLoad = (e: Event) => {
		const target = e.currentTarget as HTMLImageElement;
		target.style.opacity = '1';
	};
</script>

{#if authStore.value?.user.id === id}
	<UploadQueue />
{/if}

{#if !authStore.hasPermission('photo:read')}
	<p>{locale.photoReadDenied()}</p>
{:else if pageState.error && pageState.slides.length === 0}
	<p>{pageState.error}</p>
{:else if isEmpty}
	<p class="empty">{locale.noPhotosUploaded()}</p>
{:else}
	<div class="gallery">
		<InfiniteScroll
			onLoadMore={() => pageState.loadMore(id)}
			enabled={!pageState.loading && pageState.hasMore}
		>
			<div class="grid">
				{#each pageState.slides as item (item.id)}
					<button
						type="button"
						class="tile"
						onclick={() => pageState.openViewer(item)}
						title={item.label}
					>
						<img src={item.small} loading="lazy" alt="Tree" onload={handleLoad} />
						{#if item.label}
							<span class="badge">{item.label}</span>
						{/if}
					</button>
				{/each}
			</div>
		</InfiniteScroll>

		{#if pageState.selected}
			<ImageViewer
				item={pageState.selected}
				slides={pageState.slides}
				onClose={pageState.closeViewer}
				onSelect={pageState.selectViewer}
			/>
		{/if}
	</div>
{/if}

<style>
	.gallery {
		position: relative;
		width: 100%;
	}

	.empty {
		margin: 0;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 1px;
	}

	.tile {
		position: relative;
		display: block;
		aspect-ratio: 1/1;
		overflow: hidden;
		background-color: var(--color-surface-2);
		border: none;
		padding: 0;
		font: inherit;
		cursor: pointer;
	}

	.tile img {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: cover;
		color: transparent;
		background-color: var(--color-surface-3);
		opacity: 0;
		transition: opacity 0.1s var(--ease-standard);
	}

	.tile .badge {
		position: absolute;
		left: 6px;
		bottom: 6px;
		padding: var(--space-2xs) var(--space-2);
		border-radius: var(--radius-full);
		background-color: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-2xs);
		font-weight: 700;
		line-height: 1.2;
		letter-spacing: 0.02em;
		box-shadow: var(--shadow-sm);
	}
</style>
