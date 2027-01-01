import type { IHeatMap } from '$lib/types';

export type RankItem = {
	key: string;
	label: string;
	count: number;
	href: string;
};

export type HeatmapCell = {
	date: string;
	value: number;
	level: number;
};

export const formatStatNumber = (value: number): string => value.toLocaleString('en-US');

export const buildHeatmapCells = (data: IHeatMap[]): HeatmapCell[] => {
	const sorted = [...data].sort((a, b) => a.date.localeCompare(b.date)).slice(-364);
	const max = Math.max(...sorted.map((item) => item.value), 0);

	return sorted.map((item) => ({
		date: item.date,
		value: item.value,
		level:
			item.value === 0 || max === 0
				? 0
				: Math.min(4, Math.max(1, Math.ceil((item.value / max) * 4)))
	}));
};

export const barWidth = (value: number, max: number): string => {
	if (max <= 0) {
		return '0%';
	}

	return `${Math.max(4, (value / max) * 100).toFixed(1)}%`;
};
