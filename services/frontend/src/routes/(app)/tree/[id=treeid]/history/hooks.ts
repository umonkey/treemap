import { getUser } from '$lib/stores/userStore';
import type { IChange } from '$lib/types';
import { formatDate } from '$lib/utils/strings';
import { get } from 'svelte/store';

type Response = {
	header: string;
	body: string;
	userName: string | null;
	picture: string | null;
};

export const format = (changes: IChange[]): Response[] => {
	return changes.map((change) => {
		const date = formatDate(change.added_at);
		const user = get(getUser)(change.added_by);
		const userName = user?.name ?? '(unknown user)';

		return {
			header: `${date}, ${userName}:`,
			body: `${change.name} → ${change.value}`,
			userName: user?.name ?? null,
			picture: user?.picture ?? null
		} as Response;
	});
};
