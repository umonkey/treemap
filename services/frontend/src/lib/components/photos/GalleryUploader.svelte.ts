import type { UploadTarget } from '$lib/db';
import { queuePhoto } from '$lib/upload';

export class GalleryUploader {
	handleChange = async (targetType: UploadTarget, targetId: string, event: Event) => {
		const target = event.target as HTMLInputElement;
		const files = target.files;

		if (files && files.length > 0) {
			for (const file of Array.from(files)) {
				await queuePhoto(targetType, targetId, file);
			}

			target.value = ''; // Reset to allow selecting the same file again.
		}
	};
}
