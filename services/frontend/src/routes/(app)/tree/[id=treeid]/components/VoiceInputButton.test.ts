import { describe, expect, it } from 'vitest';
import {
	MAX_DURATION_MS,
	MIME_TYPES,
	hasReachedLimit,
	pickMimeType,
	progressFromElapsed
} from './VoiceInputButton.svelte.ts';

describe('progressFromElapsed', () => {
	it('clamps before the start to zero', () => {
		expect(progressFromElapsed(-1)).toBe(0);
		expect(progressFromElapsed(0)).toBe(0);
	});

	it('returns the elapsed fraction while recording', () => {
		expect(progressFromElapsed(MAX_DURATION_MS / 2)).toBe(0.5);
		expect(progressFromElapsed(MAX_DURATION_MS / 4)).toBe(0.25);
	});

	it('clamps at the 60-second cap', () => {
		expect(progressFromElapsed(MAX_DURATION_MS)).toBe(1);
		expect(progressFromElapsed(MAX_DURATION_MS * 2)).toBe(1);
	});

	it('handles a non-finite elapsed time', () => {
		expect(progressFromElapsed(Number.NaN)).toBe(0);
	});
});

describe('hasReachedLimit', () => {
	it('stops at exactly 60 seconds', () => {
		expect(hasReachedLimit(MAX_DURATION_MS - 1)).toBe(false);
		expect(hasReachedLimit(MAX_DURATION_MS)).toBe(true);
		expect(hasReachedLimit(MAX_DURATION_MS + 1)).toBe(true);
	});
});

describe('pickMimeType', () => {
	it('prefers webm with opus when supported', () => {
		expect(pickMimeType(() => true)).toBe('audio/webm;codecs=opus');
	});

	it('falls back through the preference order', () => {
		expect(pickMimeType((mime) => mime === 'audio/webm')).toBe('audio/webm');
		expect(pickMimeType((mime) => mime === 'audio/mp4')).toBe('audio/mp4');
		expect(pickMimeType((mime) => mime === 'audio/ogg;codecs=opus')).toBe('audio/ogg;codecs=opus');
	});

	it('returns undefined when no candidate is supported', () => {
		expect(pickMimeType(() => false)).toBeUndefined();
	});

	it('queries every candidate in preference order', () => {
		const checked: string[] = [];

		pickMimeType((mime) => {
			checked.push(mime);
			return false;
		});

		expect(checked).toEqual(MIME_TYPES);
	});
});
