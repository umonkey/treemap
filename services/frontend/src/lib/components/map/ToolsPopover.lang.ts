import { localize } from '$lib/locale';

interface StringList {
	tools: () => string;
	toolsHeading: () => string;
	editMap: () => string;
	addTree: () => string;
	addRow: () => string;
	addWater: () => string;
	addAlert: () => string;
	download: () => string;
}

class English implements StringList {
	tools = () => 'Tools';
	toolsHeading = () => 'Map tools and editing';
	editMap = () => 'Edit map';
	addTree = () => 'Add tree';
	addRow = () => 'Add row of trees';
	addWater = () => 'Add water source';
	addAlert = () => 'Add alert';
	download = () => 'Download data';
}

class Russian extends English {
	tools = () => 'Инструменты';
	toolsHeading = () => 'Инструменты карты';
	editMap = () => 'Редактировать карту';
	addTree = () => 'Добавить дерево';
	addRow = () => 'Добавить ряд деревьев';
	addWater = () => 'Добавить источник воды';
	addAlert = () => 'Добавить сигнал';
	download = () => 'Скачать данные';
}

class Armenian extends English {
	tools = () => 'Գործիքներ';
	toolsHeading = () => 'Քարտեզի գործիքներ';
	editMap = () => 'Խմբագրել քարտեզը';
	addTree = () => 'Ավելացնել ծառ';
	addRow = () => 'Ավելացնել ծառերի շարք';
	addWater = () => 'Ավելացնել ջրի աղբյուր';
	addAlert = () => 'Ավելացնել ահազանգ';
	download = () => 'Ներբեռնել տվյալները';
}

const getLocale = (): StringList =>
	localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});

export const locale = getLocale();
