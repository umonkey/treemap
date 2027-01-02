<script lang="ts">
	import MenuPopover from '$lib/components/menu/MenuPopover.svelte';
	import ClockIcon from '$lib/icons/ClockIcon.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import SearchIcon from '$lib/icons/SearchIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { statsStore } from '$lib/stores/statsStore.svelte';
	import { searchStore } from '$lib/stores/searchStore.svelte';
	import { locale as searchLocale } from './SearchControl.lang';
	import { searchState } from './SearchControl.svelte.ts';

	const handleFocusOut = (event: FocusEvent) => {
		const container = event.currentTarget as HTMLElement;
		const next = event.relatedTarget;
		if (!(next instanceof Node) || !container.contains(next)) {
			searchState.closeDropdown();
		}
	};

	const handleKeydown = (event: KeyboardEvent) => {
		if (event.key === 'Enter') {
			searchState.commit();
		} else if (event.key === 'Escape') {
			searchState.closeDropdown();
			(event.currentTarget as HTMLInputElement).blur();
		}
	};

	$effect(() => {
		searchState.syncFromStore(searchStore.value);
	});
</script>

<div class="search-shell" onfocusout={handleFocusOut}>
	<div class="search-bar" class:results-open={searchState.visibleHistory}>
		<div class="search-field">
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
				onfocus={searchState.openDropdown}
				oninput={searchState.showDropdown}
				onkeydown={handleKeydown}
				class="search-input"
				aria-label={locale.sideSearch()}
				autocomplete="off"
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

		{#if searchState.visibleHistory}
			<div class="search-results" role="listbox" aria-label={searchLocale.searchHistory()}>
				<div class="search-section">
					<div class="search-section-head">
						<span class="search-section-title">{searchLocale.searchHistory()}</span>
						{#if searchState.history.length > 0}
							<button type="button" class="search-clear-history" onclick={searchState.clearHistory}>
								{searchLocale.clear()}
							</button>
						{/if}
					</div>
					{#if searchState.filteredHistory.length > 0}
						{#each searchState.filteredHistory as term (term)}
							<button
								type="button"
								class="history-item"
								role="option"
								aria-selected="false"
								onclick={() => searchState.selectHistory(term)}
							>
								<span class="history-icon" aria-hidden="true">
									<ClockIcon />
								</span>
								<span>{term}</span>
							</button>
						{/each}
					{:else}
						<div class="result-empty">{searchLocale.noRecentSearches()}</div>
					{/if}
				</div>

				<nav class="search-footer">
					<a href={routes.search()} onclick={searchState.closeDropdown}>
						{searchLocale.advancedSearch()}
					</a>
				</nav>
			</div>
		{/if}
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
		display: flex;
		flex-direction: column;
		background: var(--surface);
		backdrop-filter: var(--blur-surface);
		-webkit-backdrop-filter: var(--blur-surface);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-md);
		transition: box-shadow 0.15s var(--ease-standard);
	}

	.search-bar.results-open {
		box-shadow: var(--shadow-lg);
	}

	.search-bar:has(.search-input:focus) {
		box-shadow:
			var(--shadow-lg),
			0 0 0 2px var(--accent);
	}

	.search-field {
		height: var(--control-size);
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 0 10px 0 3px;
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

	.search-results {
		padding: var(--space-2);
		max-height: 360px;
		overflow-y: auto;
	}

	.search-section-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: var(--space-1);
		padding: var(--space-1) var(--space-1) 0;
	}

	.search-section-title {
		font-size: var(--text-2xs);
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.06em;
		color: var(--text-muted);
	}

	.search-clear-history {
		border: 0;
		background: transparent;
		padding: 0;
		font-size: var(--text-2xs);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
	}

	.search-clear-history:hover {
		color: var(--text-primary);
	}

	.history-item {
		width: 100%;
		border: 0;
		background: transparent;
		text-align: left;
		padding: var(--space-2);
		border-radius: var(--radius-control);
		display: flex;
		align-items: center;
		gap: var(--space-2);
		cursor: pointer;
		font-size: var(--text-sm);
		color: var(--text-primary);
		transition: background var(--duration-fast);
	}

	.history-item:hover,
	.history-item:focus-visible {
		background: var(--surface-hover);
		outline: none;
	}

	.history-icon {
		flex: 0 0 auto;
		width: 14px;
		height: 14px;
		color: var(--text-muted);
	}

	.result-empty {
		padding: var(--space-3) var(--space-2);
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	.search-footer {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		margin-top: var(--space-2);
		padding-top: var(--space-2);
		border-top: 1px solid var(--border);
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.search-footer a {
		color: var(--text-muted);
		text-decoration: none;
	}

	.search-footer a:hover {
		color: var(--accent-text);
	}
</style>
