import { routes } from '$lib/routes';
import type { IChange } from '$lib/types';
import { locale } from './lang';

export type HistoryLine = {
	text: string;
	link?: {
		label: string;
		href: string;
		external?: boolean;
	};
};

export type UserHistoryGroup = {
	date: string;
	treeId: string;
	lines: HistoryLine[];
};

type MutableGroup = UserHistoryGroup & {
	latestAddedAt: number;
};

const toIsoDate = (timestampSeconds: number): string => {
	return new Date(timestampSeconds * 1000).toISOString().slice(0, 10);
};

const formatChangeLine = (change: IChange): HistoryLine => {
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

	return { text: locale.setField(change.name, change.value) };
};

export const format = (changes: IChange[]): UserHistoryGroup[] => {
	const groups = new Map<string, MutableGroup>();

	for (const change of changes) {
		if (change.name === 'thumbnail_id' || change.name === 'lon') {
			continue;
		}

		const date = toIsoDate(change.added_at);
		const key = `${date}\0${change.tree_id}`;
		const line = formatChangeLine(change);
		const existing = groups.get(key);

		if (existing) {
			existing.lines.push(line);
			if (change.added_at > existing.latestAddedAt) {
				existing.latestAddedAt = change.added_at;
			}
		} else {
			groups.set(key, {
				date,
				treeId: change.tree_id,
				lines: [line],
				latestAddedAt: change.added_at
			});
		}
	}

	return Array.from(groups.values())
		.sort((a, b) => b.latestAddedAt - a.latestAddedAt)
		.map(({ date, treeId, lines }) => ({ date, treeId, lines }));
};
