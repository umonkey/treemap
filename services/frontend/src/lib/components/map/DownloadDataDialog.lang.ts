import { localize } from '$lib/locale';

interface StringList {
	title: () => string;
	currentViewport: () => string;
	viewportTitle: () => string;
	treesInView: (count: number) => string;
	downloadGeoJson: () => string;
	recentDumps: () => string;
	loading: () => string;
	error: (description: string) => string;
	noExports: () => string;
	file: () => string;
	size: () => string;
	download: () => string;
	downloadFile: (name: string) => string;
}

class English implements StringList {
	title = () => 'Download data';
	currentViewport = () => 'Current viewport';
	viewportTitle = () => 'Export visible trees as GeoJSON';
	treesInView = (count: number) =>
		count === 1 ? '1 tree in current view' : `${count} trees in current view`;
	downloadGeoJson = () => 'Download GeoJSON';
	recentDumps = () => 'Recent database dumps';
	loading = () => 'Loading...';
	error = (description: string) => `Error: ${description}`;
	noExports = () => 'No exports available.';
	file = () => 'File';
	size = () => 'Size';
	download = () => 'Download';
	downloadFile = (name: string) => `Download ${name}`;
}

class Russian extends English {
	title = () => 'Скачать данные';
	currentViewport = () => 'Текущая область';
	viewportTitle = () => 'Экспорт видимых деревьев в GeoJSON';
	treesInView = (count: number) => `${count} деревьев в текущей области`;
	downloadGeoJson = () => 'Скачать GeoJSON';
	recentDumps = () => 'Недавние дампы базы данных';
	loading = () => 'Загрузка...';
	error = (description: string) => `Ошибка: ${description}`;
	noExports = () => 'Нет доступных экспортов.';
	file = () => 'Файл';
	size = () => 'Размер';
	download = () => 'Скачать';
	downloadFile = (name: string) => `Скачать ${name}`;
}

class Armenian extends English {
	title = () => 'Ներբեռնել տվյալները';
	currentViewport = () => 'Ընթացիկ տեսք';
	viewportTitle = () => 'Արտահանել տեսանելի ծառերը GeoJSON-ով';
	treesInView = (count: number) => `${count} ծառ ընթացիկ տեսքում`;
	downloadGeoJson = () => 'Ներբեռնել GeoJSON';
	recentDumps = () => 'Տվյալների բազայի վերջին պահուստները';
	loading = () => 'Բեռնվում է...';
	error = (description: string) => `Սխալ: ${description}`;
	noExports = () => 'Հասանելի արտահանումներ չկան:';
	file = () => 'Ֆայլ';
	size = () => 'Չափ';
	download = () => 'Ներբեռնել';
	downloadFile = (name: string) => `Ներբեռնել ${name}`;
}

const getLocale = (): StringList =>
	localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});

export const locale = getLocale();
