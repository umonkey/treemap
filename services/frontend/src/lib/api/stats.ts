import type {
	IHeatMapList,
	IResponse,
	ISpeciesStatsList,
	IStateStatsList,
	IStats,
	IStreetStatsList,
	ITopUserList,
	ITreeList
} from '$lib/types';
import { request } from './client';

export async function getStats(): Promise<IResponse<IStats>> {
	return await request('GET', 'api/trees/stats');
}

export async function getSpeciesStats(): Promise<IResponse<ISpeciesStatsList>> {
	return await request('GET', 'api/stats/species');
}

export async function getSpeciesMismatch(): Promise<IResponse<ITreeList>> {
	return await request('GET', 'api/stats/species/mismatch');
}

export async function getTopHeight(): Promise<IResponse<ITreeList>> {
	return await request('GET', 'api/stats/height');
}

export async function getTopDiameter(): Promise<IResponse<ITreeList>> {
	return await request('GET', 'api/stats/diameter');
}

export async function getTopCircumference(): Promise<IResponse<ITreeList>> {
	return await request('GET', 'api/stats/circumference');
}

export async function getTopStreets(): Promise<IResponse<IStreetStatsList>> {
	return await request('GET', 'api/stats/streets');
}

export async function getStateStats(): Promise<IResponse<IStateStatsList>> {
	return await request('GET', 'api/stats/state');
}

export async function getHeatMap(): Promise<IResponse<IHeatMapList>> {
	return await request('GET', 'api/heatmap');
}

export async function getTopUsers(): Promise<IResponse<ITopUserList>> {
	return await request('GET', 'api/stats/top-users');
}
