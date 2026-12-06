<script lang="ts">
	const {
		src,
		name,
		alt = 'userpic',
		class: className
	} = $props<{
		src?: string | null;
		name?: string | null;
		alt?: string;
		class?: string;
	}>();

	let error = $state(false);

	$effect(() => {
		void src;
		error = false;
	});

	const initial = $derived((name ?? '').trim().charAt(0).toUpperCase() || '?');

	const handleError = () => {
		error = true;
	};
</script>

<div class="userpic">
	{#if src && !error}
		<img {src} {alt} class={className} referrerpolicy="no-referrer" onerror={handleError} />
	{:else}
		<div class="userpic-fallback {className ?? ''}" aria-label={alt}>
			<span>{initial}</span>
		</div>
	{/if}
</div>

<style>
	.userpic {
		img {
			object-fit: cover;
			display: block;
		}

		.userpic-fallback {
			display: flex;
			align-items: center;
			justify-content: center;
			background-color: var(--color-surface-3);
			color: var(--color-text);
			font-weight: 600;
			line-height: 1;
			user-select: none;
			container-type: inline-size;

			span {
				font-size: 45cqi;
			}
		}
	}
</style>
