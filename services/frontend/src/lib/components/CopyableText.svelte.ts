import { showInfo } from '$lib/errors';
import { locale } from '$lib/locale';

export class CopyableTextState {
	copy = async (text: string) => {
		if (!text) return;

		try {
			await navigator.clipboard.writeText(text);
			showInfo(locale.copiedToClipboard());
		} catch (e) {
			console.error('Failed to copy text to clipboard', e);
		}
	};
}
