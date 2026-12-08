import { localize } from '$lib/locale';

interface StringList {
	title: () => string;
	notFound: () => string;
	noDescription: () => string;
	whenAddedLabel: () => string;
}

class English implements StringList {
	title = () => 'Alert';
	notFound = () => 'Alert not found';
	noDescription = () => 'No description provided';
	whenAddedLabel = () => 'Added';
}

class Russian extends English {
	title = () => 'Сигнал';
	notFound = () => 'Сигнал не найден';
	noDescription = () => 'Описание отсутствует';
	whenAddedLabel = () => 'Добавлен';
}

class Armenian extends English {
	title = () => 'Ահազանգ';
	notFound = () => 'Ահազանգը չի գտնվել';
	noDescription = () => 'Նկարագրությունը բացակայում է';
	whenAddedLabel = () => 'Ավելացված';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
