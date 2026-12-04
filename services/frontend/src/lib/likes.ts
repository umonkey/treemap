import { hasLike, likeEntity, unlikeEntity } from '$lib/api/likes';
import { isAuthenticated } from '$lib/stores/authStore';
import { likeKey, likeStore } from '$lib/stores/likeStore';
import type { LikeEntityType } from '$lib/types';
import { get } from 'svelte/store';

export const checkLike = async (entityType: LikeEntityType, entityId: string): Promise<void> => {
	const key = likeKey(entityType, entityId);

	if (key in get(likeStore)) {
		return;
	}

	if (!get(isAuthenticated)) {
		return;
	}

	const liked = await hasLike(entityType, entityId);

	likeStore.update((likes) => ({
		...likes,
		[key]: liked
	}));
};

export const like = async (entityType: LikeEntityType, entityId: string): Promise<void> => {
	const res = await likeEntity(entityType, entityId);

	if (res.status < 400) {
		const key = likeKey(entityType, entityId);
		likeStore.update((likes) => ({
			...likes,
			[key]: true
		}));

		console.debug(`[likes] ${key} liked.`);
	}
};

export const unlike = async (entityType: LikeEntityType, entityId: string): Promise<void> => {
	const res = await unlikeEntity(entityType, entityId);

	if (res.status < 400) {
		const key = likeKey(entityType, entityId);
		likeStore.update((likes) => ({
			...likes,
			[key]: false
		}));

		console.debug(`[likes] ${key} unliked.`);
	}
};
