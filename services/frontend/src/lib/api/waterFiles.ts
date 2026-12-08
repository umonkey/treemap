import type { IResponse, ITreeFile } from '$lib/types';
import { request } from './client';

/** Shape of the enriched water details response; only `files` is needed here. */
interface IWaterDetailsFiles {
	files?: ITreeFile[] | null;
}

/**
 * Return the photos of a water source.
 *
 * Water photos share the file shape used by trees, so the gallery can format
 * them with the same code.
 */
export async function getWaterFiles(id: string): Promise<IResponse<ITreeFile[]>> {
	const res = await request<IWaterDetailsFiles>('GET', `api/water/${id}`);

	if (res.status === 200 && res.data) {
		return {
			status: 200,
			data: res.data.files ?? [],
			error: undefined
		};
	}

	return {
		status: res.status,
		data: undefined,
		error: res.error
	};
}
