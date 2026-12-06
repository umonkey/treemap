import { localize } from '$lib/locale';

interface StringList {
	recentSpecies: () => string;
}

class English implements StringList {
	recentSpecies = () => 'Recent species';
}

class Russian extends English {
	recentSpecies = () => 'Недавние виды';
}

class Armenian extends English {
	recentSpecies = () => 'Վերջին տեսակները';
}

export const speciesInputLocale = localize({
	en: new English(),
	ru: new Russian(),
	hy: new Armenian()
});
