import { getUser } from '$lib/stores/userStore';
import type { IChange } from '$lib/types';
import { get } from 'svelte/store';
import { locale } from './lang';

export type HistoryGroup = {
	date: string;
	userName: string;
	lines: string[];
};

type MutableGroup = HistoryGroup & {
	latestAddedAt: number;
};

const toIsoDate = (timestampSeconds: number): string => {
	return new Date(timestampSeconds * 1000).toISOString().slice(0, 10);
};

const formatChangeLine = (change: IChange): string => {
	if (change.value === '' || change.value === null || change.value === undefined) {
		return locale.removedField(change.name);
	}

	return locale.setField(change.name, change.value);
};

export const format = (changes: IChange[]): HistoryGroup[] => {
	const groups = new Map<string, MutableGroup>();
	const resolveUser = get(getUser);

	for (const change of changes) {
		if (change.name === 'thumbnail_id') {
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
				userName: user?.name ?? locale.unknownUser(),
				lines: [line],
				latestAddedAt: change.added_at
			});
		}
	}

	return Array.from(groups.values())
		.sort((a, b) => b.latestAddedAt - a.latestAddedAt)
		.map(({ date, userName, lines }) => ({ date, userName, lines }));
};
