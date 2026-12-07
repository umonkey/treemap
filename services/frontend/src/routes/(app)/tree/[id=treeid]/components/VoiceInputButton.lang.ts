import { localize } from '$lib/locale';

interface StringList {
	title: () => string;
	processing: () => string;
	applied: () => string;
	notUnderstood: (transcript: string) => string;
	failed: () => string;
	permissionDenied: () => string;
	unsupported: () => string;
}

class English implements StringList {
	title = () => 'Hold to record a voice note';
	processing = () => 'Processing recording…';
	applied = () => 'Voice note applied';
	notUnderstood = (transcript: string) => {
		const text = transcript.trim();
		return text ? `Could not understand: ${text}` : 'Could not understand the voice note.';
	};
	failed = () => 'Could not process the recording. Please try again.';
	permissionDenied = () => 'Microphone access was denied.';
	unsupported = () => 'Voice recording is not supported in this browser.';
}

class Russian extends English {
	title = () => 'Удерживайте для голосовой заметки';
	processing = () => 'Обработка записи…';
	applied = () => 'Голосовая заметка применена';
	notUnderstood = (transcript: string) => {
		const text = transcript.trim();
		return text ? `Не удалось понять: ${text}` : 'Не удалось понять голосовую заметку.';
	};
	failed = () => 'Не удалось обработать запись. Попробуйте ещё раз.';
	permissionDenied = () => 'Доступ к микрофону запрещён.';
	unsupported = () => 'Запись голоса не поддерживается в этом браузере.';
}

class Armenian extends English {
	title = () => 'Պահեք՝ ձայնային գրառման համար';
	processing = () => 'Ձայնագրության մշակում…';
	applied = () => 'Ձայնային գրառումը կիրառվեց';
	notUnderstood = (transcript: string) => {
		const text = transcript.trim();
		return text ? `Չհաջողվեց հասկանալ՝ ${text}` : 'Չհաջողվեց հասկանալ ձայնային գրառումը։';
	};
	failed = () => 'Չհաջողվեց մշակել ձայնագրությունը։ Փորձեք կրկին։';
	permissionDenied = () => 'Միկրոֆոնի հասանելիությունը մերժված է։';
	unsupported = () => 'Ձայնագրումն այս դիտարկիչում չի աջակցվում։';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
