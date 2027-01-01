import { localize } from '$lib/locale';

interface StringList {
	trilaterate: () => string;
	trilaterateDescription: () => string;
	duplicates: () => string;
	duplicatesDescription: () => string;
	guessSpecies: () => string;
	guessSpeciesDescription: () => string;
	statistics: () => string;
	statisticsDescription: () => string;
	reports: () => string;
	reportsDescription: () => string;
	panoramas: () => string;
	panoramasDescription: () => string;
	users: () => string;
	usersDescription: () => string;
	alerts: () => string;
	alertsDescription: () => string;
	species: () => string;
	speciesDescription: () => string;
	exportData: () => string;
	exportDataDescription: () => string;
	mcp: () => string;
	mcpDescription: () => string;
	configure: () => string;
	configureDescription: () => string;
	fieldData: () => string;
	insightsLibrary: () => string;
	system: () => string;
}

class English implements StringList {
	trilaterate = () => 'Trilaterate';
	trilaterateDescription = () =>
		'Enter ground control points and distance measurements to locate a tree by trilateration.';
	duplicates = () => 'Duplicates';
	duplicatesDescription = () =>
		'Trees within a metre of each other, ready for enrichment and merge.';
	guessSpecies = () => 'Guess Species';
	guessSpeciesDescription = () =>
		'Trees with an unidentified or questionable species, ready for correction.';
	statistics = () => 'Statistics';
	statisticsDescription = () =>
		'Counts and rankings by species, status, height, trunk girth, crown diameter and address.';
	reports = () => 'Reports';
	reportsDescription = () =>
		'Pick a street to see its trees, total shade and breakdowns, with CSV export.';
	panoramas = () => 'Panoramas';
	panoramasDescription = () =>
		'Add, edit and reprocess the 360° panoramas used to photo-map trees.';
	users = () => 'Users';
	usersDescription = () => 'Browse accounts and their roles, and edit a user when needed.';
	alerts = () => 'Alert history';
	alertsDescription = () =>
		'Review citizen reports from the web and Telegram, with photos and reporter details.';
	species = () => 'Species';
	speciesDescription = () => 'Review and edit the tree species database.';
	exportData = () => 'Export';
	exportDataDescription = () => 'Download the anonymised database as a single SQLite file (ODbL).';
	mcp = () => 'MCP';
	mcpDescription = () =>
		'Create personal access tokens and connect AI agents to the tree database over the Model Context Protocol (read-only).';
	configure = () => 'Configure';
	configureDescription = () => "Edit this instance's name and description.";
	fieldData = () => 'Field & Data';
	insightsLibrary = () => 'Insights & Library';
	system = () => 'System';
}

class Russian extends English {
	trilaterate = () => 'Трилатерация';
	trilaterateDescription = () => 'Добавление дереьвев с помощью опорных точек и геометрии.';
	duplicates = () => 'Дубликаты';
	duplicatesDescription = () => 'Объединение нескольких деревьев, добавленных по ошибке, в одно.';
	guessSpecies = () => 'Определить вид';
	guessSpeciesDescription = () =>
		'Исправление данных по деревьям с неопределённым или сомнительным видом.';
	statistics = () => 'Статистика';
	statisticsDescription = () =>
		'Отчёты по видам, состоянию, высоте, обхвату ствола, диаметру кроны и адресам.';
	reports = () => 'Отчёты';
	reportsDescription = () => 'Отчёт по деревьям на определённой улице, выгрузка в CSV.';
	panoramas = () => 'Панорамы';
	panoramasDescription = () => 'Добавление и настройка уличных панорам.';
	users = () => 'Пользователи';
	usersDescription = () => 'Управление пользователями и правами доступа.';
	alerts = () => 'История сигналов';
	alertsDescription = () =>
		'Просмотр сигналов с веб-сайта и Telegram, с фотографиями и данными автора.';
	species = () => 'Виды';
	speciesDescription = () => 'Просмотр и редактирование базы видов деревьев.';
	exportData = () => 'Выгрузка';
	exportDataDescription = () =>
		'Скачать копию базу одним файлом для детальных исследований SQLite (ODbL).';
	mcp = () => 'MCP';
	mcpDescription = () =>
		'Создавайте персональные токены доступа и подключайте ИИ-агентов к базе данных деревьев по Model Context Protocol (только чтение).';
	configure = () => 'Настройки';
	configureDescription = () => 'Измените название и описание этого экземпляра.';
	fieldData = () => 'Поле и данные';
	insightsLibrary = () => 'Аналитика и библиотека';
	system = () => 'Система';
}

class Armenian extends English {
	trilaterate = () => 'Տրիլատերացիա';
	trilaterateDescription = () =>
		'Նշեք հենակետերը և հեռավորությունները՝ տրիլատերացիայով ծառի դիրքը որոշելու համար։';
	duplicates = () => 'Կրկնօրինակներ';
	duplicatesDescription = () =>
		'Միմյանցից մեկ մետրի սահմաններում գտնվող ծառեր՝ տվյալների լրացման և միավորման համար։';
	guessSpecies = () => 'Որոշել տեսակը';
	guessSpeciesDescription = () => 'Անհայտ կամ կասկածելի տեսակ ունեցող ծառեր՝ ճշգրտման համար։';
	statistics = () => 'Վիճակագրություն';
	statisticsDescription = () =>
		'Զեկույցներ ըստ տեսակի, վիճակի, բարձրության, բնի շրջագծի, սաղարթի տրամագծի և հասցեի։';
	reports = () => 'Զեկույցներ';
	reportsDescription = () => 'Ընտրեք փողոց՝ ծառերը, ընդհանուր ստվերն ու բաշխումը, CSV արտահանմամբ։';
	panoramas = () => 'Պանորամաներ';
	panoramasDescription = () =>
		'Ավելացրեք, խմբագրեք և վերամշակեք ծառերի քարտեզագրման 360° պանորամաները։';
	users = () => 'Օգտատերեր';
	usersDescription = () => 'Օգտատերերի և դերերի ցանկը՝ խմբագրման հնարավորությամբ։';
	alerts = () => 'Ահազանգերի պատմություն';
	alertsDescription = () =>
		'Դիտեք քաղաքացիների ահազանգերը վեբից և Telegram-ից՝ լուսանկարներով և հեղինակի տվյալներով։';
	species = () => 'Տեսակներ';
	speciesDescription = () => 'Դիտեք և խմբագրեք ծառերի տեսակների տվյալների բազան։';
	exportData = () => 'Արտահանում';
	exportDataDescription = () => 'Ներբեռնեք անանունացված տվյալների բազան մեկ SQLite ֆայլով (ODbL)։';
	mcp = () => 'MCP';
	mcpDescription = () =>
		'Ստեղծեք անհատական մուտքի տոկեններ և միացրեք ԱԲ գործակալներին ծառերի տվյալների բազային Model Context Protocol-ով (միայն ընթերցում)։';
	configure = () => 'Կարգավորումներ';
	configureDescription = () => 'Փոխեք այս օրինակի անունը և նկարագրությունը։';
	fieldData = () => 'Դաշտ և տվյալներ';
	insightsLibrary = () => 'Վերլուծություն և գրադարան';
	system = () => 'Համակարգ';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
