import { db } from '$lib/db';
import { updateBadge } from '$lib/utils/badges';
import { liveQuery } from 'dexie';

class UploadStore {
	pending = $state(0);
	uploading = $state(false);

	setPending = (count: number) => {
		this.pending = count;
		updateBadge(count);
	};

	setUploading = (v: boolean) => {
		this.uploading = v;
	};
}

export const uploadStore = new UploadStore();

// Automatically synchronize the pending count with the database.
liveQuery(() => db.uploads.count()).subscribe((count) => uploadStore.setPending(count));
