class EnglishLocale {
	public readonly lang: string = 'en';

	public learnTitle(): string {
		return 'Training';
	}

	public learnScore(correct: number, total: number): string {
		return `Your score is: ${correct} of ${total}`;
	}

	public learnRetry(): string {
		return 'Try again';
	}

	public learnPerfect(): string {
		return 'Perfect!';
	}

	public learnGreat(): string {
		return 'Great!';
	}

	public learnGood(): string {
		return 'Needs more work';
	}

	public learnBad(): string {
		return 'Needs a lot more work!';
	}

	public learnCorrect(): string {
		return 'Correct!';
	}

	public learnConfirm(): string {
		return 'Confirm';
	}

	public learnWrong(): string {
		return 'Wrong!';
	}

	public learnCorrectAnswer(value: string): string {
		return `Correct answer: ${value}`;
	}

	public learnContinue(): string {
		return 'Continue';
	}

	public learnBest(best: number, total: number): string {
		return `Best score: ${best} of ${total}`;
	}
}

class RussianLocale extends EnglishLocale {
	public override readonly lang = 'ru';

	public learnTitle(): string {
		return 'Тренировка';
	}

	public learnScore(correct: number, total: number): string {
		return `Твой результат: ${correct} из ${total}`;
	}

	public learnRetry(): string {
		return 'Попробовать ещё раз';
	}

	public learnPerfect(): string {
		return 'Идеально!';
	}

	public learnGreat(): string {
		return 'Отлично!';
	}

	public learnGood(): string {
		return 'Неплохо';
	}

	public learnBad(): string {
		return 'Нужно больше тренировок';
	}

	public learnCorrect(): string {
		return 'Верно!';
	}

	public learnConfirm(): string {
		return 'Проверить';
	}

	public learnWrong(): string {
		return 'Ошибка!';
	}

	public learnCorrectAnswer(value: string): string {
		return `Правильный ответ: ${value}`;
	}

	public learnContinue(): string {
		return 'Продолжить';
	}

	public learnBest(best: number, total: number): string {
		return `Лучший результат: ${best} из ${total}`;
	}
}

class ArmenianLocale extends EnglishLocale {
	public override readonly lang = 'hy';

	public learnTitle(): string {
		return 'Ուսուցում';
	}

	public learnScore(correct: number, total: number): string {
		return `Ձեր արդյունքը՝ ${correct}-ը ${total}-ից`;
	}

	public learnRetry(): string {
		return 'Կրկին փորձել';
	}

	public learnPerfect(): string {
		return 'Հիանալի!';
	}

	public learnGreat(): string {
		return 'Հիանալի!';
	}

	public learnGood(): string {
		return 'Պահանջվում է ավելի շատ աշխատանք';
	}

	public learnBad(): string {
		return 'Պահանջվում է շատ ավելի աշխատանք!';
	}

	public learnCorrect(): string {
		return 'Ճիշտ!';
	}

	public learnConfirm(): string {
		return 'Հաստատել';
	}

	public learnWrong(): string {
		return 'Սխալ!';
	}

	public learnCorrectAnswer(value: string): string {
		return `Ճիշտ պատասխան՝ ${value}`;
	}

	public learnContinue(): string {
		return 'Շարունակել';
	}

	public learnBest(best: number, total: number): string {
		return `Լավագույն արդյունքը՝ ${best}-ը ${total}-ից`;
	}
}

type LangCode = 'en' | 'ru' | 'hy';

export const getLanguageCode = (): LangCode => {
	const languages = navigator.languages || [navigator.language || 'en-US'];

	for (const lang of languages) {
		if (lang.startsWith('ru')) {
			return 'ru';
		}

		if (lang.startsWith('hy')) {
			return 'hy';
		}
	}

	return 'en';
};

const guessLocale = () => {
	const lang = getLanguageCode();

	if (lang === 'ru') {
		return new RussianLocale();
	}

	if (lang === 'hy') {
		return new ArmenianLocale();
	}

	return new EnglishLocale();
};

export const locale = guessLocale();
