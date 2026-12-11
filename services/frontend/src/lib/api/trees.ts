import { treeStore } from '$lib/stores/treeStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import { config } from '$lib/env';
import type {
	DuplicateList,
	IAddTreesRequest,
	IBounds,
	IMarkers,
	IReplaceTreeRequest,
	IResponse,
	ISingleTree,
	ITree,
	ITreeDefaults,
	ITreeList,
	ITreeUpdatePayload
} from '$lib/types';
import { getAuthHeaders, request, requestBlob } from './client';

// Return a single tree.
export async function getTree(id: string): Promise<IResponse<ISingleTree>> {
	const res = await request<ISingleTree>('GET', `api/trees/${id}`);

	if (res.status === 200 && res.data) {
		treeStore.add([res.data]);
		userStore.add(res.data.users);
	}

	return res;
}

export async function getTreeDefaults(): Promise<IResponse<ITreeDefaults>> {
	return await request<ITreeDefaults>('GET', 'api/trees/defaults');
}

export async function getMarkers(
	n: number,
	e: number,
	s: number,
	w: number,
	search?: string | null
): Promise<IResponse<IMarkers>> {
	const params = new URLSearchParams({
		n: n.toString(),
		e: e.toString(),
		s: s.toString(),
		w: w.toString()
	});

	if (search) {
		params.set('search', search);
	}

	const res = await request<IMarkers>('GET', `api/trees?${params.toString()}`);

	if (res.status === 200 && res.data) {
		treeStore.add(res.data.trees);
	}

	return res;
}

export async function getGeoJSON(
	n: number,
	e: number,
	s: number,
	w: number,
	search?: string | null,
	zoom?: number
): Promise<IResponse<IMarkers>> {
	const params = new URLSearchParams({
		n: n.toString(),
		e: e.toString(),
		s: s.toString(),
		w: w.toString()
	});

	if (search) {
		params.set('search', search);
	}

	if (zoom !== undefined) {
		params.set('zoom', zoom.toString());
	}

	return await request<IMarkers>('GET', `api/trees.geojson?${params.toString()}`);
}

export async function addTree(props: IAddTreesRequest): Promise<IResponse<ITreeList>> {
	const res = await request<ITreeList>('POST', 'api/trees', {
		body: JSON.stringify(props),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status >= 200 && res.status < 300 && res.data) {
		treeStore.add(res.data.trees);
	}

	return res;
}

export async function replaceTree(
	id: string,
	props: IReplaceTreeRequest
): Promise<IResponse<ITreeList>> {
	const res = await request<ITreeList>('PUT', `api/trees/${id}/replace`, {
		body: JSON.stringify(props),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status === 200 && res.data) {
		treeStore.add(res.data.trees);
	}

	return res;
}

async function patchTree(id: string, payload: ITreeUpdatePayload): Promise<IResponse<ITree>> {
	const res = await request<ITree>('PATCH', `api/trees/${id}`, {
		body: JSON.stringify(payload),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status === 200 && res.data) {
		console.debug(`[api] Tree ${id} updated in cache.`);
		treeStore.add([res.data]);
	}

	return res;
}

export async function updateTree(id: string, props: ITreeUpdatePayload): Promise<IResponse<ITree>> {
	return await patchTree(id, props);
}

export async function updateTreeHeight(id: string, value: number): Promise<IResponse<ITree>> {
	return await patchTree(id, { height: value });
}

export async function updateTreeSpecies(id: string, species: string): Promise<IResponse<ITree>> {
	return await patchTree(id, { species });
}

export async function updateTreeLocation(
	id: string,
	lat: number,
	lon: number
): Promise<IResponse<ITree>> {
	return await patchTree(id, { lat, lon });
}

export async function updateTreeDiameter(id: string, value: number): Promise<IResponse<ITree>> {
	return await patchTree(id, { diameter: value });
}

export async function updateTreeCircumference(
	id: string,
	value: number
): Promise<IResponse<ITree>> {
	return await patchTree(id, { circumference: value });
}

export async function updateTreeState(id: string, state: string): Promise<IResponse<ITree>> {
	return await patchTree(id, { state });
}

export async function getNewTrees(): Promise<IResponse<ITreeList>> {
	const res = await request<ITreeList>('GET', 'api/trees/new');

	if (res.status === 200 && res.data) {
		treeStore.add(res.data.trees);
		userStore.add(res.data.users);
	}

	return res;
}

export async function getUpdatedTrees({
	limit = 10,
	cursor
}: {
	limit?: number;
	cursor?: string | null;
} = {}): Promise<IResponse<ITreeList>> {
	const params = new URLSearchParams({
		limit: limit.toString()
	});

	if (cursor) {
		params.set('cursor', cursor);
	}

	const res = await request<ITreeList>('GET', `api/trees/updated?${params.toString()}`);

	if (res.status === 200 && res.data) {
		treeStore.add(res.data.trees);
		userStore.add(res.data.users);
	}

	return res;
}

export async function getLikedTrees({
	limit = 10,
	cursor
}: {
	limit?: number;
	cursor?: string | null;
} = {}): Promise<IResponse<ITreeList>> {
	const params = new URLSearchParams({
		limit: limit.toString()
	});

	if (cursor) {
		params.set('cursor', cursor);
	}

	const res = await request<ITreeList>('GET', `api/trees/liked?${params.toString()}`, {
		headers: getAuthHeaders()
	});

	if (res.status === 200 && res.data) {
		treeStore.add(res.data.trees);
		userStore.add(res.data.users);
	}

	return res;
}

export async function getDuplicates(): Promise<IResponse<DuplicateList>> {
	return await request<DuplicateList>('GET', 'api/duplicates', {
		headers: getAuthHeaders()
	});
}

export async function mergeDuplicates(src: string, dst: string): Promise<IResponse<void>> {
	return await request<void>('POST', 'api/duplicates/merge', {
		body: JSON.stringify({ src, dst }),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

export async function searchTrees(
	query: string,
	zoom?: number,
	bounds?: IBounds
): Promise<IResponse<ITreeList>> {
	const params = new URLSearchParams({
		n: (bounds ? bounds.n : 90).toString(),
		e: (bounds ? bounds.e : 180).toString(),
		s: (bounds ? bounds.s : -90).toString(),
		w: (bounds ? bounds.w : -180).toString(),
		zoom: (zoom ?? 10).toString(),
		search: query
	});

	const res = await request<ITreeList>('GET', `api/trees?${params.toString()}`);

	if (res.status === 200 && res.data) {
		treeStore.add(res.data.trees);
	}

	return res;
}

function searchTreesParams(query: string, zoom?: number, bounds?: IBounds): URLSearchParams {
	return new URLSearchParams({
		n: (bounds ? bounds.n : 90).toString(),
		e: (bounds ? bounds.e : 180).toString(),
		s: (bounds ? bounds.s : -90).toString(),
		w: (bounds ? bounds.w : -180).toString(),
		zoom: (zoom ?? 10).toString(),
		search: query
	});
}

export function getSearchTreesCSV(query: string, zoom?: number, bounds?: IBounds): string {
	return `${config.apiRoot}api/trees/search.csv?${searchTreesParams(query, zoom, bounds).toString()}`;
}

export function getSearchTreesGeoJSON(query: string, zoom?: number, bounds?: IBounds): string {
	return `${config.apiRoot}api/trees/search.geojson?${searchTreesParams(query, zoom, bounds).toString()}`;
}

export async function downloadSearchTreesGeoJSON(
	query: string,
	zoom?: number,
	bounds?: IBounds
): Promise<IResponse<Blob>> {
	return await requestBlob(
		'GET',
		`api/trees/search.geojson?${searchTreesParams(query, zoom, bounds).toString()}`
	);
}

export async function downloadSearchTreesCSV(
	query: string,
	zoom?: number,
	bounds?: IBounds
): Promise<IResponse<Blob>> {
	return await requestBlob(
		'GET',
		`api/trees/search.csv?${searchTreesParams(query, zoom, bounds).toString()}`
	);
}
