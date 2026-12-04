import { checkLike, like, unlike } from '$lib/likes';
import type { LikeEntityType } from '$lib/types';

export class LikeButtonState {
	pending = $state(false);

	load = (entityType: LikeEntityType, entityId: string): void => {
		void checkLike(entityType, entityId);
	};

	toggle = async (entityType: LikeEntityType, entityId: string, liked: boolean): Promise<void> => {
		if (this.pending) return;

		this.pending = true;
		try {
			if (liked) {
				await unlike(entityType, entityId);
			} else {
				await like(entityType, entityId);
			}
		} finally {
			this.pending = false;
		}
	};
}
