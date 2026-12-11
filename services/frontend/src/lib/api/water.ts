import { addUsers } from '$lib/stores/userStore.svelte';
import { addWaterSources } from '$lib/stores/waterStore.svelte';
import type { IResponse, IWaterSource, IWaterUpdatePayload } from '$lib/types';
import { getAuthHeaders, request } from './client';

export type IWaterFeature = {
	type: 'Feature';
	id: string;
	geometry: {
		type: 'Point';
		coordinates: [number, number];
	};
	properties: {
		id: string;
		status: string;
		created_at: number;
	};
};

export type IWaterCollection = {
	type: 'FeatureCollection';
	features: IWaterFeature[];
};

// Return water sources within the given bounds as GeoJSON.
export async function getWaterGeoJSON(
	n: number,
	e: number,
	s: number,
	w: number
): Promise<IResponse<IWaterCollection>> {
	const params = new URLSearchParams({
		n: n.toString(),
		e: e.toString(),
		s: s.toString(),
		w: w.toString()
	});

	return await request<IWaterCollection>('GET', `api/water.geojson?${params.toString()}`);
}

// Return a single water source.
export async function getWater(id: string): Promise<IResponse<IWaterSource>> {
	const res = await request<IWaterSource>('GET', `api/water/${id}`);

	if (res.status === 200 && res.data) {
		addWaterSources([res.data]);
		addUsers(res.data.users ?? []);
	}

	return res;
}

// Add a new water source.
export async function addWater(lat: number, lon: number): Promise<IResponse<IWaterSource>> {
	const res = await request<IWaterSource>('POST', 'api/water', {
		body: JSON.stringify({ lat, lon }),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status >= 200 && res.status < 300 && res.data) {
		addWaterSources([res.data]);
	}

	return res;
}

async function patchWater(
	id: string,
	payload: IWaterUpdatePayload
): Promise<IResponse<IWaterSource>> {
	const res = await request<IWaterSource>('PATCH', `api/water/${id}`, {
		body: JSON.stringify(payload),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status === 200 && res.data) {
		addWaterSources([res.data]);
	}

	return res;
}

// Update the coordinates of a water source.
export async function updateWaterLocation(
	id: string,
	lat: number,
	lon: number
): Promise<IResponse<IWaterSource>> {
	return await patchWater(id, { lat, lon });
}

// Update any editable fields of a water source.
export async function updateWater(
	id: string,
	payload: IWaterUpdatePayload
): Promise<IResponse<IWaterSource>> {
	return await patchWater(id, payload);
}
