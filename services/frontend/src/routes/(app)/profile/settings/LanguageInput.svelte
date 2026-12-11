<script lang="ts">
	import { showError } from '$lib/errors';
	import { locale as globalLocale } from '$lib/locale';
	import {
		SUPPORTED_LANGUAGES,
		languageStore,
		type LangCode
	} from '$lib/stores/languageStore.svelte';
	import DropdownInput from '$lib/ui/dropdown-input/DropdownInput.svelte';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';
	import { locale } from './LanguageInput.lang';

	const nativeNames: Record<LangCode, string> = {
		en: 'English',
		ru: 'Русский',
		hy: 'Հայերեն'
	};

	const options = SUPPORTED_LANGUAGES.map((id) => ({ id, label: nativeNames[id] }));

	const handleChange = (value: string) => {
		const code = SUPPORTED_LANGUAGES.find((id) => id === value);

		if (code === undefined) {
			return;
		}

		if (!languageStore.set(code)) {
			showError(globalLocale.toastStorageError());
		}
	};
</script>

<FormElement label={locale.languageLabel()}>
	<DropdownInput
		value={languageStore.code}
		{options}
		ariaLabel={locale.languageLabel()}
		onChange={handleChange}
	/>
</FormElement>
