import { hasLike, likeEntity, unlikeEntity } from '$lib/api/likes';
import { authStore } from '$lib/stores/authStore.svelte';
import { likeKey, likeStore } from '$lib/stores/likeStore.svelte';
import type { LikeEntityType } from '$lib/types';

export const checkLike = async (entityType: LikeEntityType, entityId: string): Promise<void> => {
	const key = likeKey(entityType, entityId);

	if (key in likeStore.items) {
		return;
	}

	if (!authStore.isAuthenticated) {
		return;
	}

	const liked = await hasLike(entityType, entityId);
	likeStore.set(entityType, entityId, liked);
};

export const like = async (entityType: LikeEntityType, entityId: string): Promise<void> => {
	const res = await likeEntity(entityType, entityId);

	if (res.status < 400) {
		likeStore.set(entityType, entityId, true);
		console.debug(`[likes] ${likeKey(entityType, entityId)} liked.`);
	}
};

export const unlike = async (entityType: LikeEntityType, entityId: string): Promise<boolean> => {
	const res = await unlikeEntity(entityType, entityId);

	if (res.status < 400) {
		likeStore.set(entityType, entityId, false);
		console.debug(`[likes] ${likeKey(entityType, entityId)} unliked.`);
		return true;
	}

	return false;
};
