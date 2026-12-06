import type {
	IResponse,
	ISpeciesDetails,
	ISpeciesList,
	ISpeciesSearchList,
	ISpeciesSuggestList
} from '$lib/types';
import { getAuthHeaders, request } from './client';

export async function searchSpecies(query: string): Promise<IResponse<ISpeciesSearchList>> {
	const params = new URLSearchParams({ query });
	return await request('GET', `api/species/search?${params}`);
}

export async function suggestSpecies(): Promise<IResponse<ISpeciesSuggestList>> {
	return await request('GET', 'api/species/suggest', {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

// Return all known species.
export async function listSpecies(): Promise<IResponse<ISpeciesList>> {
	return await request<ISpeciesList>('GET', 'api/species/list');
}

// Return a single species by its latin name.
export async function getSpecies(name: string): Promise<IResponse<ISpeciesDetails>> {
	return await request<ISpeciesDetails>('GET', `api/species/${encodeURIComponent(name)}`);
}

// Create a new species record.
export async function addSpecies(payload: {
	name: string;
	local: string;
	keywords: string[];
	wikidata_id: string;
}): Promise<IResponse<ISpeciesDetails>> {
	return await request<ISpeciesDetails>('POST', 'api/species', {
		body: JSON.stringify(payload),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

// Update an existing species record.
export async function updateSpecies(
	name: string,
	payload: {
		local?: string;
		keywords?: string[];
		wikidata_id?: string;
	}
): Promise<IResponse<ISpeciesDetails>> {
	return await request<ISpeciesDetails>('PATCH', `api/species/${encodeURIComponent(name)}`, {
		body: JSON.stringify(payload),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}
