import { locale as appLocale } from '$lib/locale';
import { routes } from '$lib/routes';
import { getUser } from '$lib/stores/userStore';
import type { IHistoryChange } from '$lib/types';
import { get } from 'svelte/store';
import { locale } from './lang';

export type HistoryLine = {
	text: string;
	emphasis?: string;
	link?: {
		label: string;
		href: string;
		external?: boolean;
	};
};

export type HistoryGroup = {
	date: string;
	userId: string;
	userName: string;
	lines: HistoryLine[];
};

type MutableGroup = HistoryGroup & {
	latestAddedAt: number;
};

const toIsoDate = (timestampSeconds: number): string => {
	return new Date(timestampSeconds * 1000).toISOString().slice(0, 10);
};

const HIDDEN_FIELDS = new Set(['thumbnail_id', 'thumbnail_file_id', 'lon']);

const formatGirth = (value: string): string => {
	const meters = Number(value);
	if (!Number.isFinite(meters)) {
		return value;
	}

	return appLocale.centimeters(Math.round(meters * 100).toString());
};

const formatChangeLine = (change: IHistoryChange): HistoryLine => {
	if (change.name === 'lat') {
		return { text: locale.setNewCoordinates() };
	}

	if (change.value === '' || change.value === null || change.value === undefined) {
		return { text: locale.removedField(change.name) };
	}

	if (change.name === 'osm_id') {
		return {
			text: locale.linkedToOsmNode(),
			link: {
				label: change.value,
				href: `https://www.openstreetmap.org/node/${change.value}`,
				external: true
			}
		};
	}

	if (change.name === 'replaced_by') {
		return {
			text: locale.replacedThisWith(),
			link: {
				label: locale.anotherTree(),
				href: routes.treeDetails(change.value)
			}
		};
	}

	if (change.name === 'replaces') {
		return {
			text: locale.replacesTree(),
			link: {
				label: change.value,
				href: routes.treeDetails(change.value)
			}
		};
	}

	if (change.name === 'species') {
		return {
			text: locale.identifiedAs(),
			emphasis: change.value
		};
	}

	if (change.name === 'height') {
		return { text: locale.heightSetTo(appLocale.meters(change.value)) };
	}

	if (change.name === 'circumference') {
		return { text: locale.girthSetTo(formatGirth(change.value)) };
	}

	if (change.name === 'diameter') {
		return { text: locale.crownSpreadSetTo(appLocale.meters(change.value)) };
	}

	if (change.name === 'address') {
		return { text: locale.addressSetTo(change.value) };
	}

	if (change.name === 'year') {
		return { text: locale.plantingDateSetTo(change.value) };
	}

	if (change.name === 'status') {
		return { text: locale.statusSetTo(appLocale.waterStatus(change.value)) };
	}

	if (change.name === 'description') {
		return { text: locale.setDescription(change.value) };
	}

	return { text: locale.setField(change.name, change.value) };
};

const deduplicateDailyChanges = (changes: IHistoryChange[]): IHistoryChange[] => {
	const latestByDayAndProp = new Map<string, IHistoryChange>();

	for (const change of changes) {
		if (HIDDEN_FIELDS.has(change.name)) {
			continue;
		}

		const key = `${toIsoDate(change.added_at)}\0${change.name}`;
		const existing = latestByDayAndProp.get(key);
		if (!existing || change.added_at >= existing.added_at) {
			latestByDayAndProp.set(key, change);
		}
	}

	return Array.from(latestByDayAndProp.values());
};

export const format = (changes: IHistoryChange[]): HistoryGroup[] => {
	const groups = new Map<string, MutableGroup>();
	const resolveUser = get(getUser);

	for (const change of deduplicateDailyChanges(changes)) {
		const date = toIsoDate(change.added_at);
		const key = `${date}\0${change.added_by}`;
		const line = formatChangeLine(change);
		const existing = groups.get(key);

		if (existing) {
			existing.lines.push(line);
			if (change.added_at > existing.latestAddedAt) {
				existing.latestAddedAt = change.added_at;
			}
		} else {
			const user = resolveUser(change.added_by);
			groups.set(key, {
				date,
				userId: change.added_by,
				userName: user?.name ?? locale.unknownUser(),
				lines: [line],
				latestAddedAt: change.added_at
			});
		}
	}

	return Array.from(groups.values())
		.sort((a, b) => b.latestAddedAt - a.latestAddedAt)
		.map(({ date, userId, userName, lines }) => ({ date, userId, userName, lines }));
};
