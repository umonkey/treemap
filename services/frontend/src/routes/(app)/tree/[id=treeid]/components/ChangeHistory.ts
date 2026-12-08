import { getFieldJournal } from '$lib/api/journal';
import PLACEHOLDER from '$lib/assets/cat.jpeg';
import { locale } from '$lib/locale';
import { addUsers, getUser } from '$lib/stores/userStore';
import type { IHistoryChange } from '$lib/types';
import { formatDate } from '$lib/utils/strings';
import { get, writable } from 'svelte/store';

type Record = {
	date: string;
	value: string;
	author: string;
	authorId?: string;
	image: string;
};

const formatValue = (change: IHistoryChange): string => {
	if (change.name !== 'circumference') {
		return change.value;
	}

	if (change.value.trim() === '') {
		return change.value;
	}

	const meters = Number(change.value);
	if (!Number.isFinite(meters)) {
		return change.value;
	}

	return locale.centimeters(Math.round(meters * 100).toString());
};

export const format = (changes: IHistoryChange[]): Record[] => {
	return changes.map((change) => {
		const user = get(getUser)(change.added_by);

		return {
			date: formatDate(change.added_at),
			value: formatValue(change),
			author: user?.name ?? '(unknown user)',
			authorId: user?.id,
			image: user?.picture ?? PLACEHOLDER
		} as Record;
	});
};

export const load = (id: string, propName: string, limit: number) => {
	const loading = writable<boolean>(true);
	const error = writable<boolean>(false);
	const history = writable<IHistoryChange[]>([]);

	getFieldJournal('tree', id, propName, undefined, limit)
		.then((res) => {
			if (res.status >= 200 && res.status < 400 && res.data) {
				history.set(res.data.props);
				addUsers(res.data.users);
			} else {
				error.set(true);
			}
		})
		.finally(() => {
			loading.set(false);
		});

	return { loading, error, history };
};
