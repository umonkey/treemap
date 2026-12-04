import { localize } from '$lib/locale';

interface StringList {
	defect: () => string;
	ecology: () => string;
}

class English implements StringList {
	defect = () => 'Defect';
	ecology = () => 'Ecology';
}

class Russian extends English {
	defect = () => 'Дефект';
	ecology = () => 'Экология';
}

class Armenian extends English {
	defect = () => 'Արատ';
	ecology = () => 'Էկոլոգիա';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
