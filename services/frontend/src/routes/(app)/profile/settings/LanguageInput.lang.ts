import { localize } from '$lib/locale';

interface StringList {
	languageLabel: () => string;
}

class English implements StringList {
	languageLabel = () => 'Language:';
}

class Russian extends English {
	languageLabel = () => 'Язык:';
}

class Armenian extends English {
	languageLabel = () => 'Լեզու։';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
