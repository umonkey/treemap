import type { UploadTarget } from '$lib/db';
import type { IPhotoFeed, IResponse, ITreeFile } from '$lib/types';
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
	const res = await request<IPhotoList>('GET', `api/media/${entityType}/${entityId}`);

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
 * Return the most recent listable photos across the instance.
 */
export async function getRecentPhotos({
	limit = 24,
	cursor
}: {
	limit?: number;
	cursor?: string | null;
} = {}): Promise<IResponse<IPhotoFeed>> {
	const params = new URLSearchParams({
		limit: limit.toString()
	});

	if (cursor) {
		params.set('cursor', cursor);
	}

	return await request<IPhotoFeed>('GET', `api/media/recent?${params.toString()}`);
}

/**
 * Attach previously uploaded files as photos to a tree, water source, or alert.
 */
export async function addPhotos(
	entityType: UploadTarget,
	entityId: string,
	files: string[]
): Promise<IResponse<void>> {
	return await request('POST', `api/media/${entityType}/${entityId}`, {
		body: JSON.stringify({ files }),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}
