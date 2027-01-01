import { localize } from '$lib/locale';

interface StringList {
	addTree: () => string;
	updates: () => string;
	bookmarks: () => string;
	otherTools: () => string;
	profile: () => string;
	signIn: () => string;
	installApp: () => string;
	back: () => string;
	menuLabel: () => string;
}

class English implements StringList {
	addTree = () => 'Add New Tree';
	updates = () => 'Updates';
	bookmarks = () => 'Bookmarks';
	otherTools = () => 'Other tools';
	profile = () => 'Profile';
	signIn = () => 'Sign in';
	installApp = () => 'Install App';
	back = () => 'Back to main menu';
	menuLabel = () => 'Application menu';
}

class Russian extends English {
	addTree = () => 'Добавить дерево';
	updates = () => 'Обновления';
	bookmarks = () => 'Закладки';
	otherTools = () => 'Другие инструменты';
	profile = () => 'Профиль';
	signIn = () => 'Войти';
	installApp = () => 'Установить приложение';
	back = () => 'Назад в главное меню';
	menuLabel = () => 'Меню приложения';
}

class Armenian extends English {
	addTree = () => 'Ավելացնել նոր ծառ';
	updates = () => 'Թարմացումներ';
	bookmarks = () => 'Էջանիշեր';
	otherTools = () => 'Այլ գործիքներ';
	profile = () => 'Պրոֆիլ';
	signIn = () => 'Մուտք գործել';
	installApp = () => 'Տեղադրել հավելվածը';
	back = () => 'Վերադառնալ հիմնական ընտրացանկ';
	menuLabel = () => 'Հավելվածի ընտրացանկ';
}

const getLocale = (): StringList =>
	localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});

export const locale = getLocale();
