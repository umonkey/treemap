import type { UploadTarget } from '$lib/db';
import type { IResponse, ITreeFile } from '$lib/types';
import { getAuthHeaders, request } from './client';

export type PhotoEntityType = UploadTarget;

interface IPhotoList {
	files?: ITreeFile[] | null;
}

/**
 * Return the photos attached to a tree, water source, or alert.
 */
export async function getPhotos(
	entityType: UploadTarget,
	entityId: string
): Promise<IResponse<ITreeFile[]>> {
	const res = await request<IPhotoList>('GET', `api/photos/${entityType}/${entityId}`);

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

/**
 * Attach previously uploaded files as photos to a tree, water source, or alert.
 */
export async function addPhotos(
	entityType: UploadTarget,
	entityId: string,
	files: string[]
): Promise<IResponse<void>> {
	return await request('POST', `api/photos/${entityType}/${entityId}`, {
		body: JSON.stringify({ files }),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}
