import { localize } from '$lib/locale';

interface StringList {
	title: () => string;
	heading: () => string;
	filterLabel: () => string;
	filterPlaceholder: () => string;
	date: () => string;
	reporter: () => string;
	description: () => string;
	loading: () => string;
	noAlerts: () => string;
	noMatches: () => string;
	unknownReporter: () => string;
	noDescription: () => string;
	error: (description: string) => string;
}

class English implements StringList {
	title = () => 'Alert history';
	heading = () => 'Alert history';
	filterLabel = () => 'Filter alert history';
	filterPlaceholder = () => 'Filter by date, reporter, or description…';
	date = () => 'Date';
	reporter = () => 'Reporter';
	description = () => 'Description';
	loading = () => 'Loading alerts…';
	noAlerts = () => 'No alerts found.';
	noMatches = () => 'No matching alerts.';
	unknownReporter = () => 'Unknown reporter';
	noDescription = () => 'No description';
	error = (description: string) => `Error loading alerts: ${description}`;
}

class Russian extends English {
	title = () => 'История сигналов';
	heading = () => 'История сигналов';
	filterLabel = () => 'Фильтр истории сигналов';
	filterPlaceholder = () => 'Фильтр по дате, автору или описанию…';
	date = () => 'Дата';
	reporter = () => 'Автор';
	description = () => 'Описание';
	loading = () => 'Загрузка сигналов…';
	noAlerts = () => 'Сигналы не найдены.';
	noMatches = () => 'Нет подходящих сигналов.';
	unknownReporter = () => 'Автор неизвестен';
	noDescription = () => 'Описание отсутствует';
	error = (description: string) => `Ошибка загрузки сигналов: ${description}`;
}

class Armenian extends English {
	title = () => 'Ահազանգերի պատմություն';
	heading = () => 'Ահազանգերի պատմություն';
	filterLabel = () => 'Զտել ահազանգերի պատմությունը';
	filterPlaceholder = () => 'Զտել ըստ ամսաթվի, հեղինակի կամ նկարագրության…';
	date = () => 'Ամսաթիվ';
	reporter = () => 'Հեղինակ';
	description = () => 'Նկարագրություն';
	loading = () => 'Ահազանգերը բեռնվում են…';
	noAlerts = () => 'Ահազանգեր չեն գտնվել։';
	noMatches = () => 'Համապատասխան ահազանգեր չեն գտնվել։';
	unknownReporter = () => 'Անհայտ հեղինակ';
	noDescription = () => 'Նկարագրությունը բացակայում է';
	error = (description: string) => `Ահազանգերի բեռնման սխալ՝ ${description}`;
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
