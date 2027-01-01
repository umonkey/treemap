import { listSpecies } from '$lib/api/species';
import type { ISpeciesListItem, IError } from '$lib/types';

export class PageState {
	species = $state<ISpeciesListItem[]>([]);
	query = $state<string>('');
	loading = $state<boolean>(true);
	error = $state<IError | null>(null);

	filteredSpecies = $derived.by(() => {
		const q = this.query.trim().toLowerCase();

		if (!q) {
			return this.species;
		}

		return this.species.filter(
			(item) =>
				item.name.toLowerCase().includes(q) ||
				item.local.toLowerCase().includes(q) ||
				item.wikidata_id.toLowerCase().includes(q)
		);
	});

	reload = async () => {
		this.loading = true;
		this.error = null;

		try {
			const res = await listSpecies();
			if (res.status === 200 && res.data) {
				this.species = res.data.species;
			} else {
				this.error = res.error || {
					code: 'load_failed',
					description: `Error ${res.status} loading species.`
				};
			}
		} catch (err) {
			console.error('Failed to reload species:', err);
			this.error = { code: 'exception', description: 'Failed to reload species.' };
		} finally {
			this.loading = false;
		}
	};
}
