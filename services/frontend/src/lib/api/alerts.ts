import { alertStore } from '$lib/stores/alertStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IResponse, IUserRead } from '$lib/types';
import { getAuthHeaders, request } from './client';

export interface IAlertProperties {
	id: string;
	created_at: number;
	description: string | null;
	status: string;
	weight: number;
}

export interface IAlertFeature {
	type: 'Feature';
	id: string;
	geometry: {
		type: 'Point';
		coordinates: [number, number];
	};
	properties: IAlertProperties;
}

export interface IAlertCollection {
	type: 'FeatureCollection';
	features: IAlertFeature[];
}

export interface IAlert {
	id: string;
	lat: number | null;
	lon: number | null;
	created_at: number;
	description: string | null;
	source: 'web' | 'telegram';
	editable: boolean;
	photo_count: number;
	comment_count: number;
}

export interface IAlertRecord {
	id: string;
	created_at: number;
	created_by: string;
	source: 'web' | 'telegram';
	username: string | null;
	language_code: string | null;
	lat: number | null;
	lon: number | null;
	description: string | null;
	status: string;
	response_text: string | null;
	responded_at: number | null;
	reported_at: number | null;
	ping_at: number | null;
}

export interface IAlertList {
	alerts: IAlertRecord[];
	users: IUserRead[];
}

export interface IAlertFull {
	alert: IAlertRecord;
	users: IUserRead[];
}

export interface IAddAlertRequest {
	lat: number;
	lon: number;
	description: string;
	files: string[];
}

export interface IUpdateAlertRequest {
	description: string;
}

export async function getActiveAlertsGeoJSON(): Promise<IResponse<IAlertCollection>> {
	return await request<IAlertCollection>('GET', 'api/alerts/active.geojson');
}

export async function addAlert(req: IAddAlertRequest): Promise<IResponse<IAlert>> {
	const res = await request<IAlert>('POST', 'api/alerts', {
		body: JSON.stringify(req),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status >= 200 && res.status < 300 && res.data) {
		alertStore.add([res.data]);
	}

	return res;
}

export async function getAlert(id: string): Promise<IResponse<IAlert>> {
	const res = await request<IAlert>('GET', `api/alerts/${id}`, {
		headers: getAuthHeaders()
	});

	if (res.status === 200 && res.data) {
		alertStore.add([res.data]);
	}

	return res;
}

export async function updateAlert(
	id: string,
	req: IUpdateAlertRequest
): Promise<IResponse<IAlert>> {
	const res = await request<IAlert>('PATCH', `api/alerts/${id}`, {
		body: JSON.stringify(req),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status === 200 && res.data) {
		alertStore.add([res.data]);
	}

	return res;
}

export async function getAlertList(): Promise<IResponse<IAlertList>> {
	const res = await request<IAlertList>('GET', 'api/alerts', {
		headers: getAuthHeaders()
	});

	if (res.status === 200 && res.data) {
		userStore.add(res.data.users ?? []);
	}

	return res;
}

export async function getAlertFull(id: string): Promise<IResponse<IAlertFull>> {
	const res = await request<IAlertFull>('GET', `api/alerts/${id}/full`, {
		headers: getAuthHeaders()
	});

	if (res.status === 200 && res.data) {
		userStore.add(res.data.users ?? []);
	}

	return res;
}
