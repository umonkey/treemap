import { localize } from '$lib/locale';

interface StringList {
	setField: (name: string, value: string) => string;
	removedField: (name: string) => string;
	setNewCoordinates: () => string;
	statusSetTo: (value: string) => string;
	unknownUser: () => string;
	noChangeHistory: () => string;
	errorLoading: (description: string) => string;
}

class English implements StringList {
	setField = (name: string, value: string) => `Set "${name}" to "${value}"`;
	removedField = (name: string) => `Removed "${name}"`;
	setNewCoordinates = () => 'Set new coordinates';
	statusSetTo = (value: string) => `Status set to ${value}`;
	unknownUser = () => '(unknown user)';
	noChangeHistory = () => 'No change history yet.';
	errorLoading = (description: string) => `Error loading the change history: ${description}`;
}

class Russian extends English {
	setField = (name: string, value: string) => `Установлено "${name}" в "${value}"`;
	removedField = (name: string) => `Удалено "${name}"`;
	setNewCoordinates = () => 'Установлены новые координаты';
	statusSetTo = (value: string) => `Статус установлен: ${value}`;
	unknownUser = () => '(неизвестный пользователь)';
	noChangeHistory = () => 'История изменений пока пуста.';
	errorLoading = (description: string) => `Не удалось загрузить историю изменений: ${description}`;
}

class Armenian extends English {
	setField = (name: string, value: string) => `"${name}"-ը սահմանվել է "${value}"`;
	removedField = (name: string) => `Հեռացվել է "${name}"-ը`;
	setNewCoordinates = () => 'Սահմանվել են նոր կոորդինատներ';
	statusSetTo = (value: string) => `Կարգավիճակը սահմանվել է ${value}`;
	unknownUser = () => '(անհայտ օգտատեր)';
	noChangeHistory = () => 'Փոփոխությունների պատմությունը դեռ դատարկ է։';
	errorLoading = (description: string) =>
		`Չհաջողվեց բեռնել փոփոխությունների պատմությունը: ${description}`;
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
