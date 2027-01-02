import { localize } from '$lib/locale';

interface StringList {
	fallbackTitle: () => string;
	unauthenticatedPrompt: () => string;
	forbiddenTitle: () => string;
	forbiddenPrompt: () => string;
	missingTitle: () => string;
	missingPrompt: () => string;
}

class English implements StringList {
	fallbackTitle = () => 'Private Instance';
	unauthenticatedPrompt = () =>
		'This map is private. Please sign in with an authorized account to continue.';
	forbiddenTitle = () => 'Access Denied';
	forbiddenPrompt = () => 'You do not have permission to access this map.';
	missingTitle = () => 'Tree Map Not Found';
	missingPrompt = () =>
		'This tree map does not exist. Please contact vladimir@kanachyerevan.am for assistance.';
}

class Russian extends English {
	fallbackTitle = () => 'Приватный инстанс';
	unauthenticatedPrompt = () =>
		'Эта карта закрыта. Пожалуйста, войдите с помощью авторизованного аккаунта, чтобы продолжить.';
	forbiddenTitle = () => 'Доступ запрещён';
	forbiddenPrompt = () => 'У вас нет прав для доступа к этой карте.';
	missingTitle = () => 'Карта деревьев не найдена';
	missingPrompt = () =>
		'Эта карта деревьев не существует. Пожалуйста, свяжитесь с vladimir@kanachyerevan.am.';
}

class Armenian extends English {
	fallbackTitle = () => 'Մասնավոր հարթակ';
	unauthenticatedPrompt = () =>
		'Այս քարտեզը փակ է։ Շարունակելու համար մուտք գործեք թույլատրված հաշվով։';
	forbiddenTitle = () => 'Մուտքը մերժված է';
	forbiddenPrompt = () => 'Դուք չունեք այս քարտեզը դիտելու թույլտվություն։';
	missingTitle = () => 'Ծառերի քարտեզը չի գտնվել';
	missingPrompt = () =>
		'Այս ծառերի քարտեզը գոյություն չունի։ Խնդրում ենք կապվել vladimir@kanachyerevan.am հասցեով։';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
