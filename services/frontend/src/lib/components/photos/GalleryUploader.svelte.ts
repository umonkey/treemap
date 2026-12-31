import type { UploadTarget } from '$lib/db';
import { queuePhotos } from '$lib/upload';

export class GalleryUploader {
	handleChange = async (targetType: UploadTarget, targetId: string, event: Event) => {
		const target = event.target as HTMLInputElement;
		const files = target.files;

		if (files && files.length > 0) {
			await queuePhotos(targetType, targetId, Array.from(files));

			target.value = ''; // Reset to allow selecting the same file again.
		}
	};
}
