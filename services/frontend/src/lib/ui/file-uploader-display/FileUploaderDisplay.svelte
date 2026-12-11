<script lang="ts">
	import FALLBACK from '$lib/assets/tree.jpg';
	import CircumferenceIcon from '$lib/icons/CircumferenceIcon.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import LazyImage from '$lib/ui/lazy-image/LazyImage.svelte';

	type Item = {
		src: string;
		busy: boolean;
		error: boolean;
		originalIndex?: number;
	};

	const { items, onRetry, small } = $props<{
		items: Item[];
		onRetry: (index: number) => void;
		small?: boolean;
	}>();

	const reversed = (items: Item[]) => {
		return items.map((item, originalIndex) => ({ ...item, originalIndex })).reverse();
	};
</script>

<div class="items" class:small={!!small}>
	{#each reversed(items) as item}
		<a
			href={authStore.value?.user.id
				? routes.userPhotos(authStore.value.user.id)
				: routes.profile()}
			class="item preview"
			class:uploading={item.busy}
			class:error={item.error}
		>
			<div class="img">
				<LazyImage src={item.src} fallback={FALLBACK} alt="preview" />
			</div>
			{#if item.busy}
				<div class="spinner">
					<SpinnerIcon />
				</div>
			{/if}
			{#if item.error}
				<button
					type="button"
					class="retry"
					onclick={(e) => {
						e.stopPropagation();
						e.preventDefault();
						if (item.originalIndex !== undefined) {
							onRetry(item.originalIndex);
						}
					}}
				>
					<CircumferenceIcon />
				</button>
			{/if}
		</a>
	{/each}
</div>

<style>
	.items {
		display: flex;
		flex-direction: row;
		gap: var(--space-sm);

		width: 100%;
		overflow-x: auto;

		height: 100px;

		/* Testing mobile UI in Storybook */
		&.small {
			height: 50px;

			.item {
				flex-basis: 50px;
			}
		}
	}

	.item {
		flex-shrink: 0;
		flex-grow: 0;
		flex-basis: 100px;

		/* Allows to position the retry icon */
		position: relative;

		aspect-ratio: 1;
		box-sizing: border-box;
		border-radius: var(--radius-md);
		overflow: hidden;

		border: 1px solid var(--color-border);

		display: block;
		text-decoration: none;
		color: inherit;

		&.uploading .img {
			opacity: 0.2;
		}

		&.error .img {
			filter: grayscale(100%);
			opacity: 0.2;
		}
	}

	.spinner,
	.retry {
		position: absolute;
		top: 0;
		left: 0;
		width: 100%;
		height: 100%;
		cursor: pointer;

		box-sizing: border-box;
		padding: var(--space-sm);
	}

	.retry {
		background-color: transparent;
		outline: none;
		border: none;
		color: var(--color-primary-fg);
	}

	@media (max-width: 1023px) {
		.items {
			height: 50px;

			.item {
				flex-basis: 50px;
			}
		}
	}
</style>
