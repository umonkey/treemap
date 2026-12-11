import type { UploadTarget } from '$lib/db';
import { authStore } from '$lib/stores/authStore.svelte';
import { queuePhoto } from '$lib/upload';

export class ClipboardUploader {
	handlePaste = async (targetType: UploadTarget, targetId: string, event: ClipboardEvent) => {
		if (!authStore.hasPermission('photo:create')) {
			return;
		}

		const items = event.clipboardData?.items;
		if (!items) {
			return;
		}

		const files: File[] = [];
		for (const item of Array.from(items)) {
			if (item.kind === 'file' && item.type.startsWith('image/')) {
				const file = item.getAsFile();
				if (file) {
					files.push(file);
				}
			}
		}

		if (files.length === 0) {
			return; // Let the browser handle text/HTML pastes.
		}

		event.preventDefault();

		for (const file of files) {
			await queuePhoto(targetType, targetId, file);
		}
	};
}
