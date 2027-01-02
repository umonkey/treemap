import { localize } from '$lib/locale';

interface StringList {
	searchHistory: () => string;
	clear: () => string;
	noRecentSearches: () => string;
	advancedSearch: () => string;
}

class English implements StringList {
	searchHistory = () => 'Search history';
	clear = () => 'Clear';
	noRecentSearches = () => 'No recent searches yet.';
	advancedSearch = () => 'Advanced search';
}

class Russian extends English {
	searchHistory = () => 'История поиска';
	clear = () => 'Очистить';
	noRecentSearches = () => 'Недавних запросов пока нет.';
	advancedSearch = () => 'Расширенный поиск';
}

class Armenian extends English {
	searchHistory = () => 'Որոնման պատմություն';
	clear = () => 'Մաքրել';
	noRecentSearches = () => 'Վերջին որոնումներ դեռ չկան։';
	advancedSearch = () => 'Ընդլայնված որոնում';
}

const getLocale = (): StringList =>
	localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});

export const locale = getLocale();
