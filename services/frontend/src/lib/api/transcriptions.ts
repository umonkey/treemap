import type { IResponse, ITranscriptionResult } from '$lib/types';
import { getAuthHeaders, request } from './client';

/** A 60-second clip plus provider latency needs a generous client timeout. */
const TIMEOUT_MS = 90_000;

/**
 * Send a recorded voice note to the API for transcription, interpretation,
 * and immediate application to the tree.
 */
export async function transcribeRecording(
	entityType: 'tree',
	entityId: string,
	audio: Blob
): Promise<IResponse<ITranscriptionResult>> {
	const controller = new AbortController();
	const timeout = window.setTimeout(() => controller.abort(), TIMEOUT_MS);

	try {
		return await request<ITranscriptionResult>('POST', `api/transcribe/${entityType}/${entityId}`, {
			body: audio,
			headers: {
				'Content-Type': audio.type || 'application/octet-stream',
				...getAuthHeaders()
			},
			signal: controller.signal
		});
	} finally {
		window.clearTimeout(timeout);
	}
}
