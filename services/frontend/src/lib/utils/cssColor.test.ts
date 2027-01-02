import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { themeStore } from '$lib/stores/themeStore.svelte';
import { resolveCssColor } from './cssColor';

describe('resolveCssColor', () => {
	let originalIsDark: boolean;

	beforeEach(() => {
		originalIsDark = themeStore.isDark;
	});

	afterEach(() => {
		themeStore.isDark = originalIsDark;
		vi.restoreAllMocks();
		vi.unstubAllGlobals();
		document.body.innerHTML = '';
	});

	it('resolves the computed color using the light color-scheme', () => {
		themeStore.isDark = false;
		let probe: HTMLElement | null = null;
		const getComputedStyleSpy = vi
			.spyOn(window, 'getComputedStyle')
			.mockImplementation((element) => {
				probe = element as HTMLElement;
				return { color: 'rgb(31, 41, 55)' } as CSSStyleDeclaration;
			});

		const color = resolveCssColor('--map-genus-label-color');

		expect(color).toBe('rgb(31, 41, 55)');
		expect(getComputedStyleSpy).toHaveBeenCalledOnce();
		expect(probe).not.toBeNull();
		expect(probe!.style.colorScheme).toBe('light');
		expect(probe!.style.color).toBe('var(--map-genus-label-color)');
		expect(probe!.style.visibility).toBe('hidden');
		expect(probe!.isConnected).toBe(false);
		expect(document.body.children).toHaveLength(0);
	});

	it('uses the dark color-scheme when the theme is dark', () => {
		themeStore.isDark = true;
		let probe: HTMLElement | null = null;
		vi.spyOn(window, 'getComputedStyle').mockImplementation((element) => {
			probe = element as HTMLElement;
			return { color: 'rgb(241, 243, 245)' } as CSSStyleDeclaration;
		});

		const color = resolveCssColor('--map-genus-label-color');

		expect(color).toBe('rgb(241, 243, 245)');
		expect(probe).not.toBeNull();
		expect(probe!.style.colorScheme).toBe('dark');
		expect(probe!.style.color).toBe('var(--map-genus-label-color)');
		expect(probe!.isConnected).toBe(false);
		expect(document.body.children).toHaveLength(0);
	});

	it('returns a safe fallback when the DOM is unavailable', () => {
		vi.stubGlobal('document', undefined);

		expect(resolveCssColor('--map-genus-label-color')).toBe('');
	});

	it('returns a safe fallback when getComputedStyle is unavailable', () => {
		vi.stubGlobal('getComputedStyle', undefined);

		expect(resolveCssColor('--map-genus-label-color')).toBe('');
	});
});
