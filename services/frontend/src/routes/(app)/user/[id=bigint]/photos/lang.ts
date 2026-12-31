import { localize } from '$lib/locale';

interface StringList {
	uploadsStart: () => string;
	uploadsRestart: () => string;
}

class English implements StringList {
	uploadsStart = () => 'Start uploads';
	uploadsRestart = () => 'Restart failed';
}

class Russian extends English {
	uploadsStart = () => 'Загрузить';
	uploadsRestart = () => 'Повторить';
}

class Armenian extends English {
	uploadsStart = () => 'Վերբեռնել';
	uploadsRestart = () => 'Վերսկսել';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
