/**
 * This bus is used by the file uploader to tell the components that a file upload was finished.
 */

import type { UploadTarget } from '$lib/db';
import mitt from 'mitt';

export type UploadSuccess = {
	targetType: UploadTarget;
	targetId: string;
};

type UploadBusEvent = {
	success: UploadSuccess;
};

export const uploadBus = mitt<UploadBusEvent>();
