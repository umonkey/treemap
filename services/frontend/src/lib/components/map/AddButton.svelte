<script lang="ts">
	import { locale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { Control, getMapContext } from 'svelte-maplibre';
	import { AddButtonLogic } from './AddButton.svelte.ts';

	const componentState = new AddButtonLogic();
	const mapContext = getMapContext();
</script>

{#if authStore.hasPermission('tree:create') || authStore.hasPermission('water:manage') || authStore.hasPermission('alert:create')}
	<Control position="bottom-right">
		<button
			class="add-button"
			type="button"
			title={locale.addButton()}
			onclick={(e) =>
				mapContext.map &&
				componentState.handleClick(mapContext.map, e.currentTarget as HTMLElement)}
		>
			<svg
				class="add-icon"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.5"
				stroke-linecap="round"
				stroke-linejoin="round"
				aria-hidden="true"
			>
				<path d="M12 5v14M5 12h14" />
			</svg>
		</button>
	</Control>
{/if}

<style>
	.add-button {
		box-sizing: border-box;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		padding: 0;
		border: 2px solid var(--color-primary-fg);
		border-radius: 50%;
		background-color: var(--map-primary-background);
		color: var(--color-primary-fg);
		cursor: pointer;
		box-shadow: var(--shadow-md);
		transition: box-shadow 0.15s var(--ease-standard);
	}

	button.add-button:not(:disabled):hover,
	button.add-button:not(:disabled):active {
		background-color: var(--map-primary-background);
	}

	.add-button:hover {
		box-shadow: var(--shadow-lg);
	}

	.add-button .add-icon {
		width: 24px;
		height: 24px;
	}
</style>
