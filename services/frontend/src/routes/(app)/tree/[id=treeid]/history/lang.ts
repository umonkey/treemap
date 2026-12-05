import { localize } from '$lib/locale';

interface StringList {
	setField: (name: string, value: string) => string;
	removedField: (name: string) => string;
	setNewCoordinates: () => string;
	linkedToOsmNode: () => string;
	replacedThisWith: () => string;
	replacesTree: () => string;
	identifiedAs: () => string;
	heightSetTo: (value: string) => string;
	girthSetTo: (value: string) => string;
	crownSpreadSetTo: (value: string) => string;
	addressSetTo: (value: string) => string;
	plantingDateSetTo: (value: string) => string;
	anotherTree: () => string;
	unknownUser: () => string;
}

class English implements StringList {
	setField = (name: string, value: string) => `Set "${name}" to "${value}"`;
	removedField = (name: string) => `Removed "${name}"`;
	setNewCoordinates = () => 'Set new coordinates';
	linkedToOsmNode = () => 'Linked to OSM node';
	replacedThisWith = () => 'Replaced this with';
	replacesTree = () => 'Replaces tree';
	identifiedAs = () => 'Identified as';
	heightSetTo = (value: string) => `Height set to ${value}`;
	girthSetTo = (value: string) => `Girth set to ${value}`;
	crownSpreadSetTo = (value: string) => `Crown spread set to ${value}`;
	addressSetTo = (value: string) => `Address set to ${value}`;
	plantingDateSetTo = (value: string) => `Planting date set to ${value}`;
	anotherTree = () => 'another tree';
	unknownUser = () => '(unknown user)';
}

class Russian extends English {
	setField = (name: string, value: string) => `Установлено "${name}" в "${value}"`;
	removedField = (name: string) => `Удалено "${name}"`;
	setNewCoordinates = () => 'Установлены новые координаты';
	linkedToOsmNode = () => 'Привязано к узлу OSM';
	replacedThisWith = () => 'Заменено на';
	replacesTree = () => 'Заменяет дерево';
	identifiedAs = () => 'Определено как';
	heightSetTo = (value: string) => `Высота установлена в ${value}`;
	girthSetTo = (value: string) => `Обхват установлен в ${value}`;
	crownSpreadSetTo = (value: string) => `Диаметр кроны установлен в ${value}`;
	addressSetTo = (value: string) => `Адрес установлен: ${value}`;
	plantingDateSetTo = (value: string) => `Год посадки установлен в ${value}`;
	anotherTree = () => 'другое дерево';
	unknownUser = () => '(неизвестный пользователь)';
}

class Armenian extends English {
	setField = (name: string, value: string) => `"${name}"-ը սահմանվել է "${value}"`;
	removedField = (name: string) => `Հեռացվել է "${name}"-ը`;
	setNewCoordinates = () => 'Սահմանվել են նոր կոորդինատներ';
	linkedToOsmNode = () => 'Կապված է OSM հանգույցի հետ';
	replacedThisWith = () => 'Փոխարինվել է';
	replacesTree = () => 'Փոխարինում է ծառը';
	identifiedAs = () => 'Որոշված է որպես';
	heightSetTo = (value: string) => `Բարձրությունը սահմանվել է ${value}`;
	girthSetTo = (value: string) => `Շրջագիծը սահմանվել է ${value}`;
	crownSpreadSetTo = (value: string) => `Պսակի տրամագիծը սահմանվել է ${value}`;
	addressSetTo = (value: string) => `Հասցեն սահմանվել է ${value}`;
	plantingDateSetTo = (value: string) => `Տնկման տարին սահմանվել է ${value}`;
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
