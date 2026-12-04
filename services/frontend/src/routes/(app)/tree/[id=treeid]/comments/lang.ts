import { localize } from '$lib/locale';

interface StringList {
	noProblemsReported: () => string;
}

class English implements StringList {
	noProblemsReported = () => 'No problems reported.';
}

class Russian extends English {
	noProblemsReported = () => 'О проблемах не сообщалось.';
}

class Armenian extends English {
	noProblemsReported = () => 'Խնդիրների մասին հաղորդումներ չկան։';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
