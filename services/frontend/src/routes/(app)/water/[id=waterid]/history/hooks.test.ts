import type { IWaterHistoryChange } from '$lib/types';
import { locale as appLocale } from '$lib/locale';
import { describe, expect, it } from 'vitest';
import { format } from './hooks';
import { locale } from './lang';

const change = (overrides: Partial<IWaterHistoryChange> = {}): IWaterHistoryChange => ({
	id: '1',
	added_at: 0,
	added_by: 'user1',
	name: 'status',
	value: 'dead',
	...overrides
});

describe('water history format', () => {
	it('formats a latitude change as new coordinates', () => {
		const groups = format([change({ name: 'lat', value: '40.1' })]);

		expect(groups[0].lines[0].text).toBe(locale.setNewCoordinates());
	});

	it('hides longitude changes', () => {
		const groups = format([change({ name: 'lon', value: '44.1' })]);

		expect(groups).toEqual([]);
	});

	it('formats a status change through the water status labels', () => {
		const groups = format([change({ name: 'status', value: 'dead' })]);

		expect(groups[0].lines[0].text).toBe(locale.statusSetTo(appLocale.waterStatus('dead')));
	});

	it('falls back to a generic field line for unknown fields', () => {
		const groups = format([change({ name: 'notes', value: 'hello' })]);

		expect(groups[0].lines[0].text).toBe(locale.setField('notes', 'hello'));
	});
});
