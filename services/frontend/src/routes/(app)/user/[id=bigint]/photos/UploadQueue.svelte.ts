import { menuBus } from '$lib/buses/menuBus';
import { type IUpload, db } from '$lib/db';
import { processUploadQueue, restartUploadQueue } from '$lib/upload';
import { liveQuery } from 'dexie';

export class UploadQueueState {
	uploads = $state<IUpload[]>([]);

	onMount = () => {
		const query = liveQuery(() => db.uploads.orderBy('created_at').reverse().toArray());

		const subscription = query.subscribe({
			next: (data) => {
				this.uploads = data;
			},
			error: (err) => console.error('Failed to load uploads:', err)
		});

		return () => subscription.unsubscribe();
	};

	processQueue = () => {
		processUploadQueue();
	};

	restartQueue = () => {
		restartUploadQueue();
	};

	openMenu = (upload: IUpload, event: MouseEvent) => {
		if (upload.id === undefined) {
			return;
		}

		menuBus.emit('showUpload', {
			uploadId: upload.id,
			x: event.clientX,
			y: event.clientY
		});
	};
}
