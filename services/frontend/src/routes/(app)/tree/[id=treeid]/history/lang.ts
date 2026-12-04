import { localize } from '$lib/locale';

interface StringList {
	setField: (name: string, value: string) => string;
	removedField: (name: string) => string;
	setNewCoordinates: () => string;
	linkedToOsmNode: () => string;
	replacedThisWith: () => string;
	anotherTree: () => string;
	unknownUser: () => string;
}

class English implements StringList {
	setField = (name: string, value: string) => `Set "${name}" to "${value}"`;
	removedField = (name: string) => `Removed "${name}"`;
	setNewCoordinates = () => 'Set new coordinates';
	linkedToOsmNode = () => 'Linked to OSM node';
	replacedThisWith = () => 'Replaced this with';
	anotherTree = () => 'another tree';
	unknownUser = () => '(unknown user)';
}

class Russian extends English {
	setField = (name: string, value: string) => `Установлено "${name}" в "${value}"`;
	removedField = (name: string) => `Удалено "${name}"`;
	setNewCoordinates = () => 'Установлены новые координаты';
	linkedToOsmNode = () => 'Привязано к узлу OSM';
	replacedThisWith = () => 'Заменено на';
	anotherTree = () => 'другое дерево';
	unknownUser = () => '(неизвестный пользователь)';
}

class Armenian extends English {
	setField = (name: string, value: string) => `"${name}"-ը սահմանվել է "${value}"`;
	removedField = (name: string) => `Հեռացվել է "${name}"-ը`;
	setNewCoordinates = () => 'Սահմանվել են նոր կոորդինատներ';
	linkedToOsmNode = () => 'Կապված է OSM հանգույցի հետ';
	replacedThisWith = () => 'Փոխարինվել է';
	anotherTree = () => 'մեկ այլ ծառով';
	unknownUser = () => '(անհայտ օգտատեր)';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
