<script lang="ts">
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import { routes } from '$lib/routes';
	import type { IGalleryItem } from '$lib/types';
	import { ImageViewerLogic } from './ImageViewer.svelte.ts';

	const {
		item,
		slides = [],
		onClose,
		onSelect
	}: {
		item: IGalleryItem;
		slides?: IGalleryItem[];
		onClose: () => void;
		onSelect?: (item: IGalleryItem) => void;
	} = $props();
	const viewer = new ImageViewerLogic();

	const subject = $derived(
		item.subjectLabel && item.subjectHref
			? { label: item.subjectLabel, href: item.subjectHref }
			: undefined
	);

	let imageEl: HTMLImageElement;

	// The panel uses backdrop-filter, which becomes the containing block for
	// fixed descendants and keeps them inside its stacking context. Moving the
	// viewer to <body> guarantees it covers the whole viewport.
	const portal = (node: HTMLElement) => {
		document.body.appendChild(node);
		return {
			destroy() {
				node.remove();
			}
		};
	};

	$effect(() => viewer.bind(onClose, slides, item.id, onSelect));

	$effect(() => viewer.bindImage(imageEl));

	// Reset zoom/pan when the displayed image changes (the component is not remounted on prop change).
	$effect(() => {
		const id = item.id;
		if (!id) return;
		viewer.reset();
	});

	// Preload adjacent slide images so swiping feels instant.
	$effect(() => {
		const index = viewer.currentIndex;
		if (index < 0) return;
		for (const neighbor of [slides[index - 1], slides[index + 1]]) {
			if (neighbor?.large) {
				const img = new Image();
				img.src = neighbor.large;
			}
		}
	});

	$effect(() => {
		window.addEventListener('keydown', viewer.handleKeydown);
		return () => window.removeEventListener('keydown', viewer.handleKeydown);
	});

	$effect(() => {
		const previous = document.body.style.overflow;
		document.body.style.overflow = 'hidden';
		return () => {
			document.body.style.overflow = previous;
		};
	});
</script>

<svelte:window onresize={viewer.handleResize} />

<div class="viewer" role="dialog" aria-modal="true" use:portal>
	<button type="button" class="backdrop" aria-label="Close" onclick={onClose}></button>
	<div
		class="track"
		class:transitioning={viewer.swipeTransitioning}
		style="transform: translateX({viewer.swipeOffsetX}px)"
		ontransitionend={(e) => {
			if (e.target === e.currentTarget && e.propertyName === 'transform') {
				viewer.finishSwipeTransition();
			}
		}}
	>
		{#if viewer.prevItem}
			<div class="slide prev">
				<img
					class="image"
					src={viewer.prevItem.large}
					alt={viewer.prevItem.label || 'Tree'}
					draggable="false"
				/>
			</div>
		{/if}
		<div class="slide current">
			<img
				class="image"
				class:pannable={viewer.canPan}
				class:dragging={viewer.dragging}
				src={item.large}
				alt={item.label || 'Tree'}
				draggable="false"
				style="transform: translate({viewer.offsetX}px, {viewer.offsetY}px) scale({viewer.scale})"
				bind:this={imageEl}
				onwheel={viewer.handleWheel}
				ondblclick={viewer.handleDblClick}
				onpointerdown={viewer.handlePointerDown}
				onpointermove={viewer.handlePointerMove}
				onpointerup={viewer.handlePointerUp}
				onpointercancel={viewer.handlePointerUp}
			/>
		</div>
		{#if viewer.nextItem}
			<div class="slide next">
				<img
					class="image"
					src={viewer.nextItem.large}
					alt={viewer.nextItem.label || 'Tree'}
					draggable="false"
				/>
			</div>
		{/if}
	</div>
	<button type="button" class="close" aria-label="Close" onclick={onClose}><CloseIcon /></button>
	{#if item.authorId && item.authorName}
		<p class="caption">
			{#if item.dateLabel}{`${item.dateLabel} by`}
			{/if}
			<a class="author-link" href={routes.userDetails(item.authorId)}>{item.authorName}</a
			>{#if subject}{`, for `}<a class="subject-link" href={subject.href}>{subject.label}</a>{/if}
		</p>
	{:else if item.description || subject}
		<p class="caption">
			{item.description}{#if subject}{#if item.description},
				{/if}for <a class="subject-link" href={subject.href}>{subject.label}</a>{/if}
		</p>
	{/if}
</div>

<style>
	.viewer {
		position: fixed;
		inset: 0;
		z-index: var(--z-viewer);
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--color-scrim-viewer);
		animation: fadeIn 0.2s ease-out;
		overflow: hidden;
		touch-action: none;
	}

	.backdrop {
		position: absolute;
		inset: 0;
		border: none;
		margin: 0;
		padding: 0;
		background: transparent;
		cursor: pointer;
	}

	.track {
		position: relative;
		z-index: 1;
		width: 100%;
		height: 100%;
		pointer-events: none;
		will-change: transform;
	}

	.track.transitioning {
		transition: transform 0.2s var(--ease-standard);
	}

	@media (prefers-reduced-motion: reduce) {
		.track.transitioning {
			transition: none;
		}
	}

	.slide {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		pointer-events: none;
	}

	.slide.prev {
		transform: translateX(-100%);
	}

	.slide.current {
		transform: translateX(0);
	}

	.slide.next {
		transform: translateX(100%);
	}

	.image {
		max-width: 100%;
		max-height: 100%;
		object-fit: contain;
		transform-origin: center center;
		will-change: transform;
		user-select: none;
		-webkit-user-drag: none;
		touch-action: none;
		cursor: default;
	}

	.slide.current .image {
		pointer-events: auto;
	}

	.image.pannable {
		cursor: grab;
	}

	.image.pannable.dragging {
		cursor: grabbing;
	}

	.close {
		position: absolute;
		z-index: 2;
		top: 1rem;
		right: 1rem;
		width: 32px;
		height: 32px;
		padding: var(--space-xs);
		display: flex;
		align-items: center;
		justify-content: center;
		border: none;
		border-radius: var(--radius-md);
		background: var(--color-scrim);
		color: var(--color-primary-fg);
		cursor: pointer;
	}

	.caption {
		position: absolute;
		z-index: 2;
		bottom: 1rem;
		left: 50%;
		transform: translateX(-50%);
		max-width: 80vw;
		margin: 0;
		padding: var(--space-xs) var(--space-sm);
		border-radius: var(--radius-sm);
		background-color: var(--color-scrim);
		color: var(--color-primary-fg);
		font-size: var(--text-sm);
		line-height: 1.3;
		text-align: center;
		pointer-events: none;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		-webkit-box-orient: vertical;
		line-clamp: 2;
		overflow: hidden;
	}

	.caption a,
	.caption a:hover,
	.caption a:visited,
	.caption a:focus,
	.caption a:active {
		pointer-events: auto;
		color: inherit;
		text-decoration: none;
	}

	@media screen and (max-width: 1023px) {
		.caption {
			bottom: 1rem;
		}
	}
</style>
