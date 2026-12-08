import { locale as appLocale } from '$lib/locale';
import { getUser } from '$lib/stores/userStore';
import type { IWaterHistoryChange } from '$lib/types';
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

const HIDDEN_FIELDS = new Set(['lon']);

const formatChangeLine = (change: IWaterHistoryChange): HistoryLine => {
	if (change.name === 'lat') {
		return { text: locale.setNewCoordinates() };
	}

	if (change.value === '' || change.value === null || change.value === undefined) {
		return { text: locale.removedField(change.name) };
	}

	if (change.name === 'status') {
		return { text: locale.statusSetTo(appLocale.waterStatus(change.value)) };
	}

	return { text: locale.setField(change.name, change.value) };
};

export const format = (changes: IWaterHistoryChange[]): HistoryGroup[] => {
	const groups = new Map<string, MutableGroup>();
	const resolveUser = get(getUser);

	for (const change of changes) {
		if (HIDDEN_FIELDS.has(change.name)) {
			continue;
		}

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
