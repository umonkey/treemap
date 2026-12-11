import { ls } from '$lib/utils/localStorage';

export type LangCode = 'en' | 'ru' | 'hy';

export const SUPPORTED_LANGUAGES = ['en', 'ru', 'hy'] as const satisfies readonly LangCode[];

const STORAGE_KEY = 'language';

const FALLBACK_LANGUAGE: LangCode = 'en';

const isLangCode = (value: unknown): value is LangCode =>
	value === 'en' || value === 'ru' || value === 'hy';

const browserLanguages = (): readonly string[] => {
	if (typeof navigator === 'undefined') {
		return [];
	}

	return navigator.languages || [navigator.language || 'en-US'];
};

export const guessLanguageCode = (languages?: readonly string[]): LangCode => {
	const candidates = languages ?? browserLanguages();

	for (const lang of candidates) {
		if (lang.startsWith('ru')) {
			return 'ru';
		}

		if (lang.startsWith('hy')) {
			return 'hy';
		}
	}

	return FALLBACK_LANGUAGE;
};

const initialCode = (): LangCode => {
	const stored = ls.read<unknown>(STORAGE_KEY);

	return isLangCode(stored) ? stored : guessLanguageCode();
};

class LanguageStore {
	code = $state<LangCode>(initialCode());

	set = (code: LangCode): boolean => {
		this.code = code;
		return ls.write(STORAGE_KEY, code);
	};
}

export const languageStore = new LanguageStore();
