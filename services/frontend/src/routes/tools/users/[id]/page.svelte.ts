import { getUser } from '$lib/api/users';
import { addUsers, getUser as getCachedUser } from '$lib/stores/userStore.svelte';
import type { IUserWithRights, IError } from '$lib/types';

export class PageState {
	response = $state<IUserWithRights | null>(null);
	user = $derived(
		this.response
			? {
					...this.response,
					user: getCachedUser(this.response.user.id) ?? this.response.user
				}
			: null
	);
	loading = $state<boolean>(true);
	error = $state<IError | null>(null);
	currentId = $state<string>('');

	reload = async (id: string) => {
		if (this.currentId === id && this.response) return;
		this.currentId = id;
		this.loading = true;
		this.error = null;

		try {
			const res = await getUser(id);
			if (res.status === 200 && res.data) {
				addUsers([res.data.user]);
				this.response = res.data;
			} else {
				this.error = res.error || {
					code: 'load_failed',
					description: `Error ${res.status} loading user.`
				};
			}
		} catch (err) {
			console.error('Failed to reload user:', err);
			this.error = { code: 'exception', description: 'Failed to reload user.' };
		} finally {
			this.loading = false;
		}
	};
}
