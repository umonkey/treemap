import { beforeEach, describe, expect, it } from 'vitest';
import { PROGRESS_KEY, loadProgress, recordRound } from './progress';

const DEFAULTS = { bestRate: 0, rounds: 0, lastPlayedAt: 0 };

describe('progress', () => {
	beforeEach(() => {
		localStorage.clear();
	});

	it('returns defaults when nothing is stored', () => {
		expect(loadProgress()).toEqual(DEFAULTS);
	});

	it('records the first round', () => {
		const progress = recordRound(0.7, 1234);

		expect(progress).toEqual({ bestRate: 0.7, rounds: 1, lastPlayedAt: 1234 });
		expect(JSON.parse(localStorage.getItem(PROGRESS_KEY) ?? 'null')).toEqual(progress);
	});

	it('keeps the best rate and increments rounds', () => {
		recordRound(0.7, 1000);

		const progress = recordRound(0.5, 2000);

		expect(progress).toEqual({ bestRate: 0.7, rounds: 2, lastPlayedAt: 2000 });
	});

	it('falls back to defaults for corrupt data', () => {
		localStorage.setItem(PROGRESS_KEY, '{not json');

		expect(loadProgress()).toEqual(DEFAULTS);
	});

	it('discards records with out-of-range values', () => {
		localStorage.setItem(
			PROGRESS_KEY,
			JSON.stringify({ bestRate: 1.5, rounds: 1, lastPlayedAt: 1000 })
		);

		expect(loadProgress()).toEqual(DEFAULTS);

		localStorage.setItem(
			PROGRESS_KEY,
			JSON.stringify({ bestRate: 0.5, rounds: -1, lastPlayedAt: 1000 })
		);

		expect(loadProgress()).toEqual(DEFAULTS);
	});
});
