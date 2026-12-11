import { db } from '$lib/db';
import { showError } from '$lib/errors';
import { locale } from '$lib/locale';
import { updateBadge } from '$lib/utils/badges';
import { ls } from '$lib/utils/localStorage';
import { liveQuery } from 'dexie';

const AUTOUPLOAD_KEY = 'autoUpload';

class UploadStore {
	pending = $state(0);
	autoupload = $state<boolean>(ls.read(AUTOUPLOAD_KEY) ?? true);
	uploading = $state(false);

	setAutoupload = (v: boolean) => {
		this.autoupload = v;
		if (!ls.write(AUTOUPLOAD_KEY, v)) {
			showError(locale.toastStorageError());
		}
	};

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
