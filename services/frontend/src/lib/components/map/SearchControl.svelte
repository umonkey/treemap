<script lang="ts">
	import MenuPopover from '$lib/components/menu/MenuPopover.svelte';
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

<div class="search-shell">
	<div class="search-bar">
		<button
			type="button"
			class="search-burger"
			title={locale.sideTools()}
			aria-label={locale.sideTools()}
			aria-expanded={searchState.menuOpen}
			onclick={searchState.toggleMenu}
		>
			<svg
				width="18"
				height="18"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				stroke-linecap="round"
				aria-hidden="true"
			>
				<path d="M4 7h16M4 12h16M4 17h16" />
			</svg>
		</button>
		<input
			type="search"
			placeholder={locale.searchPrompt(statsStore.value?.count)}
			bind:value={searchState.value}
			onkeydown={(e) => e.key === 'Enter' && searchState.commit()}
			class="search-input"
			aria-label={locale.sideSearch()}
		/>
		{#if searchState.value}
			<button type="button" class="search-clear" onclick={searchState.clear} title="Clear search">
				<CloseIcon />
			</button>
		{/if}
		<span class="search-icon" aria-hidden="true">
			<SearchIcon />
		</span>
	</div>

	<MenuPopover open={searchState.menuOpen} onClose={searchState.closeMenu} />
</div>

<style>
	.search-shell {
		font-family: var(--font-sans);
		position: fixed;
		top: calc(var(--map-edge) + env(safe-area-inset-top));
		left: calc(var(--map-edge) + env(safe-area-inset-left));
		z-index: var(--z-map-controls);
		width: min(340px, calc(100vw - var(--map-edge) * 2 - var(--control-size) - 10px));
	}

	.search-bar {
		height: var(--control-size);
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 0 10px 0 3px;
		background: var(--surface);
		backdrop-filter: var(--blur-surface);
		-webkit-backdrop-filter: var(--blur-surface);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-md);
		transition: box-shadow 0.15s var(--ease-standard);
	}

	.search-bar:has(.search-input:focus) {
		box-shadow:
			var(--shadow-lg),
			0 0 0 2px var(--accent);
	}

	.search-burger {
		flex: 0 0 auto;
		width: 30px;
		height: 30px;
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-primary);
		display: grid;
		place-items: center;
		cursor: pointer;
		transition: background 0.15s;
	}

	.search-burger:hover {
		background: var(--surface-hover);
	}

	.search-burger[aria-expanded='true'] {
		color: var(--accent-text);
		background: var(--accent-soft);
	}

	.search-icon {
		flex: 0 0 auto;
		color: var(--text-muted);
		display: grid;
		place-items: center;

		:global(svg) {
			width: 16px;
			height: 16px;
		}
	}

	.search-input {
		flex: 1 1 auto;
		min-width: 0;
		border: 0;
		background: transparent;
		font-size: var(--text-sm);
		outline: none;
		padding: 0 2px;
		color: var(--text-primary);
	}

	.search-input::placeholder {
		color: var(--text-muted);
	}

	.search-clear {
		flex: 0 0 auto;
		width: 24px;
		height: 24px;
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-muted);
		display: grid;
		place-items: center;
		cursor: pointer;
		padding: 0;

		:global(svg) {
			width: 15px;
			height: 15px;
		}
	}

	.search-clear:hover {
		color: var(--text-primary);
	}
</style>
