import { getAuthHeaders, request } from '$lib/api/client';
import type { IResponse, LikeEntityType } from '$lib/types';

export async function hasLike(entityType: LikeEntityType, entityId: string): Promise<boolean> {
	const res = await request<void>('HEAD', `api/likes/${entityType}/${entityId}`, {
		headers: {
			...getAuthHeaders()
		}
	});

	return res.status === 204;
}

export async function likeEntity(
	entityType: LikeEntityType,
	entityId: string
): Promise<IResponse<void>> {
	return await request('POST', `api/likes/${entityType}/${entityId}`, {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

export async function unlikeEntity(
	entityType: LikeEntityType,
	entityId: string
): Promise<IResponse<void>> {
	return await request('DELETE', `api/likes/${entityType}/${entityId}`, {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}
