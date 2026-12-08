import type { IResponse, IUploadTicket } from '$lib/types';
import { getAuthHeaders, request } from './client';

// Add previously uploaded files as photos to a tree.
export async function addPhotos(tree_id: string, files: string[]): Promise<IResponse<void>> {
	const headers: HeadersInit = {
		'Content-Type': 'application/json',
		...getAuthHeaders()
	};

	return await request('POST', `api/trees/${tree_id}/photos`, {
		body: JSON.stringify({ files }),
		headers
	});
}

// Add previously uploaded files as photos to a water source.
export async function addWaterPhotos(water_id: string, files: string[]): Promise<IResponse<void>> {
	const headers: HeadersInit = {
		'Content-Type': 'application/json',
		...getAuthHeaders()
	};

	return await request('POST', `api/water/${water_id}/photos`, {
		body: JSON.stringify({ files }),
		headers
	});
}

/**
 * Ask the API for a presigned upload ticket.
 */
export async function createUploadTicket(
	size: number,
	contentType: string
): Promise<IResponse<IUploadTicket>> {
	return await request<IUploadTicket>('POST', 'api/upload', {
		body: JSON.stringify({
			size,
			content_type: contentType
		}),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

/**
 * Transfer the file bytes to object storage using the presigned URL.
 */
export async function putFileToStorage(
	url: string,
	file: Blob,
	onProgress?: (p: number) => void
): Promise<IResponse<void>> {
	try {
		const start = performance.now();

		const uploadResult = await new Promise<{
			ok: boolean;
			status: number;
			statusText: string;
		}>((resolve, reject) => {
			const xhr = new XMLHttpRequest();
			xhr.open('PUT', url);

			if (onProgress) {
				xhr.upload.onprogress = (e) => {
					if (e.lengthComputable) {
						const percentComplete = Math.round((e.loaded / e.total) * 100);
						onProgress(percentComplete);
					}
				};
			}

			xhr.onload = () => {
				resolve({
					ok: xhr.status >= 200 && xhr.status < 300,
					status: xhr.status,
					statusText: xhr.statusText
				});
			};

			xhr.onerror = () => {
				reject(new Error('Network error during upload'));
			};

			xhr.send(file);
		});

		const duration = Math.round(performance.now() - start);
		console.log(`[api] File upload took ${duration} ms, status=${uploadResult.status}`);

		if (!uploadResult.ok) {
			return {
				status: uploadResult.status,
				data: undefined,
				error: {
					code: 'upload_error',
					description: `Failed to upload file to S3: ${uploadResult.statusText}`
				}
			};
		}
	} catch (e) {
		return {
			status: 500,
			data: undefined,
			error: {
				code: 'upload_error',
				description: (e as Error).message
			}
		};
	}

	return {
		status: 200,
		data: undefined,
		error: undefined
	};
}

/**
 * Finalize an uploaded file so the backend starts processing it.
 */
export async function finishUpload(id: string): Promise<IResponse<void>> {
	return await request<void>('POST', `api/upload/${id}/finish`, {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

/**
 * This is how you upload all files.
 * The response is the file id, which is then used for adding photos to trees.
 */
export async function uploadSingleFile(
	file: Blob,
	onProgress?: (p: number) => void
): Promise<IResponse<string>> {
	const ticketRes = await createUploadTicket(file.size, file.type || 'application/octet-stream');

	if (ticketRes.status !== 200 || !ticketRes.data) {
		return {
			status: ticketRes.status,
			data: undefined,
			error: ticketRes.error
		};
	}

	const { id, url } = ticketRes.data;

	const putRes = await putFileToStorage(url, file, onProgress);

	if (putRes.error) {
		return {
			status: putRes.status,
			data: undefined,
			error: putRes.error
		};
	}

	const finishRes = await finishUpload(id);

	if (finishRes.status >= 400) {
		return {
			status: finishRes.status,
			data: undefined,
			error: finishRes.error
		};
	}

	return {
		status: 200,
		data: id,
		error: undefined
	};
}

export async function deleteFile(id: string): Promise<IResponse<void>> {
	return await request('DELETE', `api/files/${id}`, {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}
