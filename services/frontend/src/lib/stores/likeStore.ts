import type { LikeEntityType } from '$lib/types';
import { derived, writable } from 'svelte/store';

export const likeKey = (entityType: LikeEntityType, entityId: string): string =>
	`${entityType}:${entityId}`;

export const likeStore = writable<Record<string, boolean>>({});

export const isLiked = derived(likeStore, ($likeStore) => {
	return (entityType: LikeEntityType, entityId: string): boolean =>
		$likeStore[likeKey(entityType, entityId)] === true;
});
