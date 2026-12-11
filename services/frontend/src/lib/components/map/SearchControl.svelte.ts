import { untrack } from 'svelte';
import { searchStore } from '$lib/stores/searchStore.svelte';
import { goto, routes } from '$lib/routes';

class SearchState {
	value = $state('');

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

	commit = async () => {
		await goto(routes.searchQuery(this.value));
	};

	clear = () => {
		this.value = '';
		searchStore.set(undefined);
		this.commit();
	};
}

export const searchState = new SearchState();
