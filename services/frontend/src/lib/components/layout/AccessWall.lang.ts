import { localize } from '$lib/locale';

interface StringList {
	fallbackTitle: () => string;
	unauthenticatedPrompt: () => string;
	forbiddenTitle: () => string;
	forbiddenPrompt: () => string;
}

class English implements StringList {
	fallbackTitle = () => 'Private Instance';
	unauthenticatedPrompt = () =>
		'This map is private. Please sign in with an authorized account to continue.';
	forbiddenTitle = () => 'Access Denied';
	forbiddenPrompt = () => 'You do not have permission to access this map.';
}

class Russian extends English {
	fallbackTitle = () => 'Приватный инстанс';
	unauthenticatedPrompt = () =>
		'Эта карта закрыта. Пожалуйста, войдите с помощью авторизованного аккаунта, чтобы продолжить.';
	forbiddenTitle = () => 'Доступ запрещён';
	forbiddenPrompt = () => 'У вас нет прав для доступа к этой карте.';
}

class Armenian extends English {
	fallbackTitle = () => 'Մասնավոր հարթակ';
	unauthenticatedPrompt = () =>
		'Այս քարտեզը փակ է։ Շարունակելու համար մուտք գործեք թույլատրված հաշվով։';
	forbiddenTitle = () => 'Մուտքը մերժված է';
	forbiddenPrompt = () => 'Դուք չունեք այս քարտեզը դիտելու թույլտվություն։';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
