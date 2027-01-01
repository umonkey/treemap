import { localize } from '$lib/locale';

interface StringList {
	title: () => string;
	heading: () => string;
	treesCount: (count: string) => string;
	tabsLabel: () => string;
	overview: () => string;
	reports: () => string;
	globalActivity: () => string;
	heatmapSubtitle: (total: string) => string;
	heatmapLabel: () => string;
	heatmapHint: () => string;
	dayUpdates: (date: string, count: string) => string;
	less: () => string;
	more: () => string;
	contributorsTitle: () => string;
	last30Days: () => string;
	updatesSuffix: () => string;
	noContributors: () => string;
	noActivity: () => string;
	loading: () => string;
	error: (description: string) => string;
	reportTypesLabel: () => string;
	reportSpecies: () => string;
	reportStreets: () => string;
	reportHeight: () => string;
	reportDiameter: () => string;
	reportGirth: () => string;
	reportStates: () => string;
	speciesSub: () => string;
	streetsSub: () => string;
	heightSub: () => string;
	diameterSub: () => string;
	girthSub: () => string;
	noData: () => string;
}

class English implements StringList {
	title = () => 'Statistics';
	heading = () => 'Statistics';
	treesCount = (count: string) => `${count} trees`;
	tabsLabel = () => 'Statistics sections';
	overview = () => 'Overview';
	reports = () => 'Reports';
	globalActivity = () => 'Global activity';
	heatmapSubtitle = (total: string) => `${total} updates · last 52 weeks`;
	heatmapLabel = () => 'User activity heatmap';
	heatmapHint = () => 'Hover or tap a day to see updates';
	dayUpdates = (date: string, count: string) => `${date} · ${count} updates`;
	less = () => 'Less';
	more = () => 'More';
	contributorsTitle = () => 'Top 5 contributors';
	last30Days = () => 'Last 30 days';
	updatesSuffix = () => ' updates';
	noContributors = () => 'No contributions in the last 30 days.';
	noActivity = () => 'No activity data yet.';
	loading = () => 'Loading statistics…';
	error = (description: string) => `Error loading statistics: ${description}`;
	reportTypesLabel = () => 'Report types';
	reportSpecies = () => 'Top species';
	reportStreets = () => 'Top streets';
	reportHeight = () => 'Trees by height';
	reportDiameter = () => 'Trees by diameter';
	reportGirth = () => 'Trees by girth';
	reportStates = () => 'State stats';
	speciesSub = () => 'Species vs count';
	streetsSub = () => 'Street vs count';
	heightSub = () => 'Top 10 tallest trees';
	diameterSub = () => 'Top 10 widest trees';
	girthSub = () => 'Top 10 thickest trees';
	noData = () => 'No data yet.';
}

class Russian extends English {
	title = () => 'Статистика';
	heading = () => 'Статистика';
	treesCount = (count: string) => `${count} деревьев`;
	tabsLabel = () => 'Разделы статистики';
	overview = () => 'Обзор';
	reports = () => 'Отчёты';
	globalActivity = () => 'Общая активность';
	heatmapSubtitle = (total: string) => `${total} обновлений · последние 52 недели`;
	heatmapLabel = () => 'Тепловая карта активности';
	heatmapHint = () => 'Наведите или нажмите на день, чтобы увидеть обновления';
	dayUpdates = (date: string, count: string) => `${date} · ${count} обновлений`;
	less = () => 'Меньше';
	more = () => 'Больше';
	contributorsTitle = () => 'Топ-5 участников';
	last30Days = () => 'Последние 30 дней';
	updatesSuffix = () => ' обновлений';
	noContributors = () => 'Нет вклада за последние 30 дней.';
	noActivity = () => 'Данных об активности пока нет.';
	loading = () => 'Загрузка статистики…';
	error = (description: string) => `Ошибка загрузки статистики: ${description}`;
	reportTypesLabel = () => 'Типы отчётов';
	reportSpecies = () => 'Топ видов';
	reportStreets = () => 'Топ улиц';
	reportHeight = () => 'Деревья по высоте';
	reportDiameter = () => 'Деревья по диаметру';
	reportGirth = () => 'Деревья по обхвату';
	reportStates = () => 'Статистика состояний';
	speciesSub = () => 'Виды и количество';
	streetsSub = () => 'Улицы и количество';
	heightSub = () => '10 самых высоких деревьев';
	diameterSub = () => '10 самых широких деревьев';
	girthSub = () => '10 деревьев с наибольшим обхватом';
	noData = () => 'Данных пока нет.';
}

class Armenian extends English {
	title = () => 'Վիճակագրություն';
	heading = () => 'Վիճակագրություն';
	treesCount = (count: string) => `${count} ծառ`;
	tabsLabel = () => 'Վիճակագրության բաժիններ';
	overview = () => 'Ակնարկ';
	reports = () => 'Հաշվետվություններ';
	globalActivity = () => 'Ընդհանուր ակտիվություն';
	heatmapSubtitle = (total: string) => `${total} թարմացում · վերջին 52 շաբաթը`;
	heatmapLabel = () => 'Օգտվողների ակտիվության ջերմային քարտեզ';
	heatmapHint = () => 'Սավառեք կամ սեղմեք օրվա վրա՝ թարմացումները տեսնելու համար';
	dayUpdates = (date: string, count: string) => `${date} · ${count} թարմացում`;
	less = () => 'Քիչ';
	more = () => 'Շատ';
	contributorsTitle = () => 'Լավագույն 5 ներդրողներ';
	last30Days = () => 'Վերջին 30 օրը';
	updatesSuffix = () => ' թարմացում';
	noContributors = () => 'Վերջին 30 օրվա ընթացքում ներդրումներ չկան։';
	noActivity = () => 'Ակտիվության տվյալներ դեռ չկան։';
	loading = () => 'Վիճակագրության բեռնում…';
	error = (description: string) => `Վիճակագրության բեռնման սխալ՝ ${description}`;
	reportTypesLabel = () => 'Հաշվետվության տեսակներ';
	reportSpecies = () => 'Լավագույն տեսակներ';
	reportStreets = () => 'Լավագույն փողոցներ';
	reportHeight = () => 'Ծառերը ըստ բարձրության';
	reportDiameter = () => 'Ծառերը ըստ տրամագծի';
	reportGirth = () => 'Ծառերը ըստ բնի շրջագծի';
	reportStates = () => 'Վիճակների վիճակագրություն';
	speciesSub = () => 'Տեսակը և քանակը';
	streetsSub = () => 'Փողոցը և քանակը';
	heightSub = () => '10 ամենաբարձր ծառերը';
	diameterSub = () => '10 ամենալայն ծառերը';
	girthSub = () => '10 առավել հաստ բնով ծառերը';
	noData = () => 'Տվյալներ դեռ չկան։';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
