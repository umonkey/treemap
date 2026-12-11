import { showError } from '$lib/errors';
import { locale } from '$lib/locale';
import { ls } from '$lib/utils/localStorage';

const STORAGE_KEY = 'app_settings';

interface ISettings {
	keepAwake: boolean;
}

const DEFAULT_SETTINGS: ISettings = {
	keepAwake: true
};

const getInitialSettings = (): ISettings => {
	const stored = ls.read<ISettings>(STORAGE_KEY);
	if (stored) {
		return { ...DEFAULT_SETTINGS, ...stored };
	}
	return DEFAULT_SETTINGS;
};

class SettingsStore {
	keepAwake = $state<boolean>(getInitialSettings().keepAwake);

	setKeepAwake = (v: boolean) => {
		this.keepAwake = v;
		if (!ls.write(STORAGE_KEY, { keepAwake: v })) {
			showError(locale.toastStorageError());
		}
	};
}

export const settingsStore = new SettingsStore();
