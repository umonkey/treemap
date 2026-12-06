<script lang="ts">
	/**
	 * This is part of the tree page, an additional header
	 * with the tree title and the (...) button for additional
	 * actions.
	 **/

	import { menuBus } from '$lib/buses/menuBus';
	import DotsIcon from '$lib/icons/DotsIcon.svelte';
	import { routes } from '$lib/routes';
	import { formatSpecies } from '$lib/utils/trees';

	const {
		id,
		title,
		address = undefined,
		padded
	} = $props<{
		id: string;
		title: string;
		address?: string | null;
		padded?: boolean;
	}>();

	const onMenu = (e: MouseEvent) => {
		menuBus.emit('show', { id, x: e.clientX, y: e.clientY });
	};
</script>

<div class="tree-title" class:padded={!!padded}>
	<h1>
		<strong>{formatSpecies(title)}</strong>
		{#if address}
			&middot; <a href={routes.searchAddress(address)}>{address}</a>{/if}
	</h1>
	<button class="edit" onclick={onMenu} type="button">
		<DotsIcon />
	</button>
</div>

<style>
	.tree-title {
		display: flex;
		justify-content: space-between;
		align-items: center;
		height: 50px;
		padding: 0;
		gap: var(--space-sm);

		/* hot-fix the extra padding on the tree details page */
		margin-top: calc(var(--space-md) * -1);

		h1 {
			flex-grow: 1;

			font-size: var(--text-sm);
			font-weight: 400;
			line-height: 50px;
			margin: 0;

			white-space: nowrap;
			overflow: hidden;
			text-overflow: ellipsis;
		}

		button {
			flex-basis: 50px;
			flex-shrink: 0;
			flex-grow: 0;

			border: none;
			background-color: transparent;
			cursor: pointer;
			color: var(--color-text-muted);

			height: 50px;
			width: 50px;
			padding: var(--space-sm);
		}
	}

	.padded {
		padding: 0 var(--space-sm);
	}
</style>
