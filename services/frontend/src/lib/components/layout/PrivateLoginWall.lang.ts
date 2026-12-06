import { localize } from '$lib/locale';

interface StringList {
	fallbackTitle: () => string;
	prompt: () => string;
}

class English implements StringList {
	fallbackTitle = () => 'Private Instance';
	prompt = () => 'This map is private. Please sign in with an authorized account to continue.';
}

class Russian extends English {
	fallbackTitle = () => 'Приватный инстанс';
	prompt = () =>
		'Эта карта закрыта. Пожалуйста, войдите с помощью авторизованного аккаунта, чтобы продолжить.';
}

class Armenian extends English {
	fallbackTitle = () => 'Մասնավոր հարթակ';
	prompt = () => 'Այս քարտեզը փակ է։ Շարունակելու համար մուտք գործեք թույլատրված հաշվով։';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
