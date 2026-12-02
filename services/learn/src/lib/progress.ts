/**
 * Browser-local quiz progress. There is no backend and no user identity: the
 * record only tracks the player's own best score on this device.
 */

export const PROGRESS_KEY = 'learn:progress:v1';

export interface Progress {
	bestRate: number;
	rounds: number;
	lastPlayedAt: number;
}

const DEFAULTS: Progress = {
	bestRate: 0,
	rounds: 0,
	lastPlayedAt: 0
};

const isAvailable = (): boolean => {
	return typeof window !== 'undefined' && typeof localStorage !== 'undefined';
};

const read = (): unknown => {
	if (!isAvailable()) {
		return undefined;
	}

	try {
		const value = localStorage.getItem(PROGRESS_KEY);

		if (value === null) {
			return undefined;
		}

		return JSON.parse(value);
	} catch (e) {
		console.error(`[progress] Error reading ${PROGRESS_KEY}`, e);
		return undefined;
	}
};

const write = (value: Progress): void => {
	if (!isAvailable()) {
		return;
	}

	try {
		localStorage.setItem(PROGRESS_KEY, JSON.stringify(value));
	} catch (e) {
		// Private mode, quota, or disabled storage: progress is optional.
		console.error(`[progress] Error writing ${PROGRESS_KEY}`, e);
	}
};

const isValid = (value: unknown): value is Progress => {
	if (typeof value !== 'object' || value === null) {
		return false;
	}

	const { bestRate, rounds, lastPlayedAt } = value as Record<string, unknown>;

	return (
		typeof bestRate === 'number' &&
		Number.isFinite(bestRate) &&
		bestRate >= 0 &&
		bestRate <= 1 &&
		typeof rounds === 'number' &&
		Number.isInteger(rounds) &&
		rounds >= 0 &&
		typeof lastPlayedAt === 'number' &&
		Number.isFinite(lastPlayedAt)
	);
};

export function loadProgress(): Progress {
	const value = read();

	return isValid(value) ? value : { ...DEFAULTS };
}

export function recordRound(rate: number, now = Date.now()): Progress {
	const current = loadProgress();
	const clamped = Number.isFinite(rate) ? Math.min(Math.max(rate, 0), 1) : 0;

	const next: Progress = {
		bestRate: Math.max(current.bestRate, clamped),
		rounds: current.rounds + 1,
		lastPlayedAt: now
	};

	write(next);

	return next;
}
