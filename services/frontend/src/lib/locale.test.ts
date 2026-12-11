import { cleanup, render } from '@testing-library/svelte';
import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { getLanguageCode, locale, localize } from '$lib/locale';
import { languageStore } from '$lib/stores/languageStore.svelte';
import StateInput from '$lib/ui/state-input/StateInput.svelte';

describe('locale', () => {
	beforeEach(() => {
		localStorage.clear();
		languageStore.code = 'en';
	});

	afterEach(() => {
		cleanup();
	});

	it('reads the language code and localize() selection from the store', () => {
		const labels = {
			en: { title: 'A' },
			ru: { title: 'B' },
			hy: { title: 'C' }
		};

		expect(getLanguageCode()).toBe('en');
		expect(localize(labels).title).toBe('A');

		languageStore.code = 'ru';

		expect(getLanguageCode()).toBe('ru');
		expect(localize(labels).title).toBe('B');
	});

	it('follows the store on the locale façade', () => {
		expect(locale.lang).toBe('en');

		languageStore.code = 'ru';

		expect(locale.lang).toBe('ru');
	});

	it('re-renders template expressions reading locale when the language changes', () => {
		const english = locale.stateLabel();
		const { container } = render(StateInput, {
			props: { value: 'alive', onChange: () => {} }
		});
		const label = () =>
			container.querySelector('.form-element > label > span')?.textContent?.trim();

		expect(label()).toBe(english);

		languageStore.code = 'ru';
		flushSync();

		expect(label()).toBe(locale.stateLabel());
		expect(label()).not.toBe(english);
	});
});
