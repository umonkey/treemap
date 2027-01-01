import { describe, expect, it } from 'vitest';
import { barWidth, buildHeatmapCells, formatStatNumber } from './format';

describe('formatStatNumber', () => {
	it('formats numbers with thousands separators', () => {
		expect(formatStatNumber(123456)).toBe('123,456');
	});
});

describe('buildHeatmapCells', () => {
	it('uses the last 364 days in chronological order', () => {
		const data = Array.from({ length: 365 }, (_, index) => ({
			date: new Date(Date.UTC(2026, 0, 1 + index)).toISOString().slice(0, 10),
			value: index
		}));

		const cells = buildHeatmapCells(data);

		expect(cells).toHaveLength(364);
		expect(cells[0].date).toBe('2026-01-02');
		expect(cells[363].date).toBe('2026-12-31');
	});

	it('assigns levels from zero to four', () => {
		const cells = buildHeatmapCells([
			{ date: '2026-01-01', value: 0 },
			{ date: '2026-01-02', value: 2 },
			{ date: '2026-01-03', value: 4 },
			{ date: '2026-01-04', value: 6 },
			{ date: '2026-01-05', value: 8 }
		]);

		expect(cells.map((cell) => cell.level)).toEqual([0, 1, 2, 3, 4]);
	});
});

describe('barWidth', () => {
	it('keeps a minimum width and handles an empty maximum', () => {
		expect(barWidth(1, 100)).toBe('4.0%');
		expect(barWidth(50, 100)).toBe('50.0%');
		expect(barWidth(1, 0)).toBe('0%');
	});
});
