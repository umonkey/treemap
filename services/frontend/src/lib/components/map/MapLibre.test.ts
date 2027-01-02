import { describe, expect, it } from 'vitest';
import { resolveBaseLayer } from './MapLibre.svelte.ts';

const asUrl = (value: string | object): URL => {
	expect(typeof value).toBe('string');
	return new URL(value as string);
};

describe('resolveBaseLayer', () => {
	it('uses the light style for the light theme', () => {
		const url = asUrl(resolveBaseLayer('light', false));

		expect(url.pathname).toBe('/maps/base-v4-light/style.json');
	});

	it('uses the dark style for the dark theme', () => {
		const url = asUrl(resolveBaseLayer('light', true));

		expect(url.pathname).toBe('/maps/base-v4-dark/style.json');
	});

	it('uses the light details style for the basic layer in the light theme', () => {
		const url = asUrl(resolveBaseLayer('basic', false));

		expect(url.pathname).toBe('/maps/openstreetmap/style.json');
	});

	it('uses the dark details style for the basic layer in the dark theme', () => {
		const url = asUrl(resolveBaseLayer('basic', true));

		expect(url.pathname).toBe('/maps/openstreetmap-dark/style.json');
	});

	it('keeps the Google satellite style unchanged in both themes', () => {
		const light = resolveBaseLayer('google', false);
		const dark = resolveBaseLayer('google', true);

		expect(dark).toBe(light);
		expect(light).toMatchObject({
			version: 8,
			sources: {
				'google-satellite': {
					type: 'raster',
					tiles: ['https://mt1.google.com/vt/lyrs=y&x={x}&y={y}&z={z}']
				}
			}
		});
	});

	it('falls back to the base style for default and unknown bases', () => {
		expect(asUrl(resolveBaseLayer(undefined, false)).pathname).toBe(
			'/maps/base-v4-light/style.json'
		);
		expect(asUrl(resolveBaseLayer(undefined, true)).pathname).toBe('/maps/base-v4-dark/style.json');
		expect(asUrl(resolveBaseLayer('unknown', false)).pathname).toBe(
			'/maps/base-v4-light/style.json'
		);
		expect(asUrl(resolveBaseLayer('unknown', true)).pathname).toBe('/maps/base-v4-dark/style.json');
	});

	it.each(['light', 'basic'])('preserves the key and language query parameters for %s', (base) => {
		for (const isDark of [false, true]) {
			const url = asUrl(resolveBaseLayer(base, isDark));

			expect(url.searchParams.has('key')).toBe(true);
			expect(url.searchParams.has('language')).toBe(true);
		}
	});
});
