import type { LikeEntityType } from '$lib/types';

export const likeKey = (entityType: LikeEntityType, entityId: string): string =>
	`${entityType}:${entityId}`;

class LikeStore {
	items = $state<Record<string, boolean>>({});

	isLiked = (entityType: LikeEntityType, entityId: string): boolean =>
		this.items[likeKey(entityType, entityId)] === true;

	set = (entityType: LikeEntityType, entityId: string, liked: boolean) => {
		this.items[likeKey(entityType, entityId)] = liked;
	};

	addAll = (items: Record<string, boolean>) => {
		Object.assign(this.items, items);
	};

	reset = () => {
		this.items = {};
	};
}

export const likeStore = new LikeStore();
