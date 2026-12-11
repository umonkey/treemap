import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const storage = vi.hoisted(() => ({
	read: vi.fn((): unknown => undefined),
	write: vi.fn((): boolean => true)
}));

vi.mock('$lib/utils/localStorage', () => ({
	ls: storage
}));

type LanguageModule = typeof import('./languageStore.svelte');

const loadLanguageModule = async (): Promise<LanguageModule> => {
	vi.resetModules();
	return await import('./languageStore.svelte');
};

const stubLanguages = (languages: string[]): void => {
	vi.stubGlobal('navigator', { languages, language: languages[0] ?? 'en-US' });
};

describe('guessLanguageCode', () => {
	beforeEach(() => {
		storage.read.mockReset();
		storage.read.mockReturnValue(undefined);
		storage.write.mockReset();
		storage.write.mockReturnValue(true);
	});

	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('returns the first supported browser language', async () => {
		stubLanguages(['hy-AM', 'ru']);
		const { guessLanguageCode } = await loadLanguageModule();

		expect(guessLanguageCode(['hy-AM', 'ru'])).toBe('hy');
	});

	it('detects Russian', async () => {
		const { guessLanguageCode } = await loadLanguageModule();

		expect(guessLanguageCode(['ru-RU'])).toBe('ru');
	});

	it('falls back to English for unsupported languages', async () => {
		const { guessLanguageCode } = await loadLanguageModule();

		expect(guessLanguageCode(['en-US'])).toBe('en');
	});

	it('handles an empty language list safely', async () => {
		const { guessLanguageCode } = await loadLanguageModule();

		expect(guessLanguageCode([])).toBe('en');
	});

	it('guesses from navigator when languages are omitted', async () => {
		stubLanguages(['ru-RU']);
		const { guessLanguageCode } = await loadLanguageModule();

		expect(guessLanguageCode()).toBe('ru');
	});

	it('returns English when navigator is unavailable', async () => {
		vi.stubGlobal('navigator', undefined);
		const { guessLanguageCode } = await loadLanguageModule();

		expect(guessLanguageCode()).toBe('en');
	});
});

describe('languageStore', () => {
	beforeEach(() => {
		storage.read.mockReset();
		storage.read.mockReturnValue(undefined);
		storage.write.mockReset();
		storage.write.mockReturnValue(true);
	});

	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('prefers a persisted valid language over the browser guess', async () => {
		stubLanguages(['hy-AM']);
		storage.read.mockReturnValue('ru');
		const { languageStore } = await loadLanguageModule();

		expect(storage.read).toHaveBeenCalledWith('language');
		expect(languageStore.code).toBe('ru');
	});

	it('falls back to the browser guess for an invalid persisted value', async () => {
		stubLanguages(['hy-AM']);
		storage.read.mockReturnValue('de');
		const { languageStore } = await loadLanguageModule();

		expect(languageStore.code).toBe('hy');
	});

	it('falls back to English when nothing is available', async () => {
		vi.stubGlobal('navigator', undefined);
		const { languageStore } = await loadLanguageModule();

		expect(languageStore.code).toBe('en');
	});

	it('updates the code and persists it on set', async () => {
		stubLanguages(['en-US']);
		const { languageStore } = await loadLanguageModule();

		const written = languageStore.set('ru');

		expect(written).toBe(true);
		expect(languageStore.code).toBe('ru');
		expect(storage.write).toHaveBeenCalledWith('language', 'ru');
	});

	it('keeps the code but reports a failed write', async () => {
		stubLanguages(['en-US']);
		storage.write.mockReturnValue(false);
		const { languageStore } = await loadLanguageModule();

		const written = languageStore.set('ru');

		expect(written).toBe(false);
		expect(languageStore.code).toBe('ru');
	});
});
