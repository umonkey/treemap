import { localize } from '$lib/locale';

interface StringList {
	placeholder: () => string;
	send: () => string;
	today: () => string;
	yesterday: () => string;
	daysAgo: (days: number) => string;
}

class English implements StringList {
	placeholder = () => 'Report a problem, e.g. pruning needed...';
	send = () => 'Send';
	today = () => 'today';
	yesterday = () => 'yesterday';
	daysAgo = (days: number) => (days === 1 ? '1 day ago' : `${days} days ago`);
}

class Russian extends English {
	placeholder = () => 'Сообщить о проблеме, например: нужна обрезка...';
	send = () => 'Отправить';
	today = () => 'сегодня';
	yesterday = () => 'вчера';
	daysAgo = (days: number) => {
		const mod10 = days % 10;
		const mod100 = days % 100;

		if (mod10 === 1 && mod100 !== 11) {
			return `${days} день назад`;
		}

		if (mod10 >= 2 && mod10 <= 4 && (mod100 < 10 || mod100 >= 20)) {
			return `${days} дня назад`;
		}

		return `${days} дней назад`;
	};
}

class Armenian extends English {
	placeholder = () => 'Հաղորդել խնդրի մասին, օր.՝ էտման կարիք կա...';
	send = () => 'Ուղարկել';
	today = () => 'այսօր';
	yesterday = () => 'երեկ';
	daysAgo = (days: number) => `${days} օր առաջ`;
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
