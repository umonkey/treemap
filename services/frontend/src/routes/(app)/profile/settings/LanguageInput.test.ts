import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { languageStore } from '$lib/stores/languageStore.svelte';
import LanguageInput from './LanguageInput.svelte';

describe('LanguageInput', () => {
	beforeEach(() => {
		localStorage.clear();
		languageStore.code = 'en';
	});

	afterEach(() => {
		cleanup();
	});

	it('shows the native language names and switches the store', async () => {
		const { container } = render(LanguageInput);

		const label = container.querySelector('.form-element > label > span');
		expect(label?.textContent?.trim()).toBe('Language:');

		const trigger = container.querySelector('button.trigger') as HTMLButtonElement;
		expect(trigger).not.toBeNull();

		await fireEvent.click(trigger);

		const options = Array.from(container.querySelectorAll('ul.options button[role="option"]'));
		expect(options.map((option) => option.textContent?.trim())).toEqual([
			'English',
			'Русский',
			'Հայերեն'
		]);

		const armenian = options.find((option) => option.textContent?.trim() === 'Հայերեն');
		expect(armenian).toBeDefined();
		await fireEvent.click(armenian!);

		expect(languageStore.code).toBe('hy');
	});
});
