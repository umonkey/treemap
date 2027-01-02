import { untrack } from 'svelte';
import { searchStore } from '$lib/stores/searchStore.svelte';
import { goto, routes } from '$lib/routes';
import { ls } from '$lib/utils/localStorage';

const HISTORY_KEY = 'treemap-search-history';
const MAX_HISTORY = 6;

const loadHistory = (): string[] => {
	const stored = ls.read<unknown>(HISTORY_KEY);
	if (!Array.isArray(stored)) return [];
	return stored.filter(
		(item): item is string => typeof item === 'string' && item.trim().length > 0
	);
};

class SearchState {
	value = $state('');
	menuOpen = $state(false);
	dropdownOpen = $state(false);
	history = $state<string[]>([]);

	filteredHistory = $derived.by(() => {
		const query = this.value.trim().toLowerCase();
		if (!query) return this.history;
		return this.history.filter((term) => term.toLowerCase().includes(query));
	});

	visibleHistory = $derived(
		this.dropdownOpen && (this.value.trim() === '' || this.filteredHistory.length > 0)
	);

	constructor() {
		this.value = searchStore.value ?? '';
	}

	syncFromStore = (storeValue: string | undefined) => {
		untrack(() => {
			if (storeValue !== undefined && storeValue !== this.value) {
				this.value = storeValue;
			}
		});
	};

	openDropdown = () => {
		this.history = loadHistory();
		this.dropdownOpen = true;
	};

	showDropdown = () => {
		this.dropdownOpen = true;
	};

	closeDropdown = () => {
		this.dropdownOpen = false;
	};

	toggleMenu = () => {
		this.dropdownOpen = false;
		this.menuOpen = !this.menuOpen;
	};

	closeMenu = () => {
		this.menuOpen = false;
	};

	addToHistory = (term: string) => {
		const clean = term.trim();
		if (!clean) return;
		const next = [
			clean,
			...loadHistory().filter((item) => item.toLowerCase() !== clean.toLowerCase())
		].slice(0, MAX_HISTORY);
		ls.write(HISTORY_KEY, next);
		this.history = next;
	};

	clearHistory = () => {
		ls.write(HISTORY_KEY, []);
		this.history = [];
	};

	selectHistory = async (term: string) => {
		this.value = term;
		this.addToHistory(term);
		await this.commit();
	};

	commit = async () => {
		this.addToHistory(this.value);
		this.dropdownOpen = false;
		await goto(routes.searchQuery(this.value));
	};

	clear = () => {
		this.value = '';
		searchStore.set(undefined);
		this.commit();
	};
}

export const searchState = new SearchState();
