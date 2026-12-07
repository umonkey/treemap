import { transcribeRecording } from '$lib/api/transcriptions';
import { showError, showInfo, showWarning } from '$lib/errors';
import { locale } from './VoiceInputButton.lang';

export const MAX_DURATION_MS = 60_000;
export const POLL_INTERVAL_MS = 100;

/** Preference order for the browser recording container. */
export const MIME_TYPES = [
	'audio/webm;codecs=opus',
	'audio/webm',
	'audio/mp4',
	'audio/ogg;codecs=opus'
];

/** Return the first supported MIME type, or undefined to use the browser default. */
export const pickMimeType = (isSupported: (mimeType: string) => boolean): string | undefined => {
	for (const mimeType of MIME_TYPES) {
		if (isSupported(mimeType)) {
			return mimeType;
		}
	}

	return undefined;
};

/** Elapsed time as a 0..1 fraction of the maximum duration. */
export const progressFromElapsed = (elapsedMs: number, maxMs: number = MAX_DURATION_MS): number => {
	if (!Number.isFinite(elapsedMs) || elapsedMs <= 0) {
		return 0;
	}

	if (maxMs <= 0) {
		return 1;
	}

	return Math.min(elapsedMs, maxMs) / maxMs;
};

export const hasReachedLimit = (elapsedMs: number, maxMs: number = MAX_DURATION_MS): boolean => {
	return elapsedMs >= maxMs;
};

export class VoiceInputButtonLogic {
	recording = $state(false);
	processing = $state(false);
	progress = $state(0);

	#recorder: MediaRecorder | undefined;
	#stream: MediaStream | undefined;
	#chunks: Blob[] = [];
	#interval: number | undefined;
	#startedAt = 0;
	#starting = false;
	#stopRequested = false;
	#sending = false;

	canRecord = (): boolean => {
		return (
			typeof navigator !== 'undefined' &&
			typeof navigator.mediaDevices?.getUserMedia === 'function' &&
			typeof MediaRecorder !== 'undefined'
		);
	};

	start = async (entityType: 'tree', entityId: string, onApplied?: () => void): Promise<void> => {
		if (this.recording || this.processing || this.#starting) {
			return;
		}

		if (!this.canRecord()) {
			showWarning(locale.unsupported());
			return;
		}

		this.#starting = true;
		this.#stopRequested = false;
		this.progress = 0;

		let stream: MediaStream;

		try {
			stream = await navigator.mediaDevices.getUserMedia({ audio: true });
		} catch {
			this.#starting = false;
			showError(locale.permissionDenied());
			return;
		}

		if (this.#stopRequested) {
			stream.getTracks().forEach((track) => track.stop());
			this.#starting = false;
			return;
		}

		const mimeType = pickMimeType((mime) => MediaRecorder.isTypeSupported(mime));

		let recorder: MediaRecorder;

		try {
			recorder = mimeType ? new MediaRecorder(stream, { mimeType }) : new MediaRecorder(stream);
		} catch {
			stream.getTracks().forEach((track) => track.stop());
			this.#starting = false;
			showError(locale.failed());
			return;
		}

		this.#stream = stream;
		this.#recorder = recorder;
		this.#chunks = [];
		this.#sending = false;
		this.#startedAt = Date.now();

		recorder.ondataavailable = (event: BlobEvent) => {
			if (event.data.size > 0) {
				this.#chunks.push(event.data);
			}
		};

		recorder.onstop = () => {
			this.#stopTracks();
			void this.#send(entityType, entityId, onApplied);
		};

		recorder.start(250);
		this.recording = true;
		this.#starting = false;
		this.#interval = window.setInterval(() => {
			const elapsed = Date.now() - this.#startedAt;
			this.progress = progressFromElapsed(elapsed);

			if (hasReachedLimit(elapsed)) {
				this.stop(entityType, entityId, onApplied);
			}
		}, POLL_INTERVAL_MS);
	};

	stop = (entityType: 'tree', entityId: string, onApplied?: () => void): void => {
		if (!this.recording) {
			// The pointer was released before the microphone stream resolved.
			this.#stopRequested = true;
			return;
		}

		this.#clearInterval();
		this.recording = false;
		this.progress = 0;

		const recorder = this.#recorder;

		if (recorder && recorder.state !== 'inactive') {
			recorder.stop();
			return;
		}

		this.#stopTracks();
		void this.#send(entityType, entityId, onApplied);
	};

	cancel = (): void => {
		this.#stopRequested = true;
		this.#starting = false;
		this.#clearInterval();
		this.recording = false;
		this.progress = 0;

		const recorder = this.#recorder;

		if (recorder) {
			recorder.ondataavailable = null;
			recorder.onstop = null;

			if (recorder.state !== 'inactive') {
				recorder.stop();
			}
		}

		this.#recorder = undefined;
		this.#chunks = [];
		this.#stopTracks();
	};

	#send = async (entityType: 'tree', entityId: string, onApplied?: () => void): Promise<void> => {
		if (this.#sending) {
			return;
		}

		if (this.#chunks.length === 0) {
			showError(locale.failed());
			return;
		}

		this.#sending = true;
		this.processing = true;

		const mimeType = this.#recorder?.mimeType || 'audio/webm';
		const audio = new Blob(this.#chunks, { type: mimeType });

		this.#chunks = [];
		this.#recorder = undefined;

		try {
			const response = await transcribeRecording(entityType, entityId, audio);

			if (response.status !== 200 || !response.data) {
				showError(locale.failed());
				return;
			}

			if (response.data.understood) {
				showInfo(locale.applied());
				onApplied?.();
			} else {
				showWarning(locale.notUnderstood(response.data.text));
			}
		} catch {
			showError(locale.failed());
		} finally {
			this.processing = false;
			this.#sending = false;
		}
	};

	#clearInterval = (): void => {
		if (this.#interval !== undefined) {
			window.clearInterval(this.#interval);
			this.#interval = undefined;
		}
	};

	#stopTracks = (): void => {
		this.#stream?.getTracks().forEach((track) => track.stop());
		this.#stream = undefined;
	};
}
