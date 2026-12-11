<script lang="ts">
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import SearchIcon from '$lib/icons/SearchIcon.svelte';
	import { locale } from '$lib/locale';
	import { statsStore } from '$lib/stores/statsStore.svelte';
	import { searchStore } from '$lib/stores/searchStore.svelte';
	import { searchState } from './SearchControl.svelte.ts';

	$effect(() => {
		searchState.syncFromStore(searchStore.value);
	});
</script>

<div class="search-container">
	<div class="search-group">
		<div class="search-icon">
			<SearchIcon />
		</div>
		<input
			type="text"
			placeholder={locale.searchPrompt(statsStore.value?.count)}
			bind:value={searchState.value}
			onkeydown={(e) => e.key === 'Enter' && searchState.commit()}
			class="search-input"
		/>
		{#if searchState.value}
			<button type="button" class="clear-button" onclick={searchState.clear} title="Clear search">
				<CloseIcon />
			</button>
		{/if}
	</div>
</div>

<style>
	.search-container {
		position: absolute;
		top: calc(10px + env(safe-area-inset-top));
		left: calc(50px + env(safe-area-inset-left));
		z-index: 10;
		color-scheme: light;
	}

	@media screen and (max-width: 600px) {
		.search-container {
			right: calc(50px + env(safe-area-inset-right));
		}
	}

	.search-group {
		display: flex;
		align-items: center;
		height: 29px;
		padding: 0 var(--space-sm);
		background: var(--color-bg);
		border-radius: 4px;
		box-shadow: 0 0 0 2px rgba(0, 0, 0, 0.1);
	}

	.search-icon {
		width: 20px;
		height: 20px;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--color-text-muted);
		margin-right: var(--space-xs);
		flex-shrink: 0;
	}

	.search-input {
		border: none;
		outline: none;
		font-size: var(--text-sm);
		width: 100%;
		height: 100%;
		background: transparent;
		color: var(--color-text);
	}

	.clear-button {
		width: 20px;
		height: 20px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: none;
		border: none;
		cursor: pointer;
		color: var(--color-text-muted);
		padding: 0;
		flex-shrink: 0;
	}

	.clear-button:hover {
		color: var(--color-text);
	}

	:global(.search-icon svg),
	:global(.clear-button svg) {
		width: 16px;
		height: 16px;
	}

	@media screen and (max-width: 600px) {
		.search-container {
			right: 50px;
		}
	}

	@media screen and (min-width: 601px) {
		.search-group {
			min-width: 250px;
		}
	}
</style>
