// Returns map page route.
// Depending on the search status, this does or does not add the search query.

import { routes } from '$lib/routes';
import { searchStore } from '$lib/stores/searchStore.svelte';

export const mapHome = (): string => {
	const query = searchStore.value;

	if (query) {
		return routes.searchQuery(query);
	}

	return routes.map();
};
