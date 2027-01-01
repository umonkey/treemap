import { getUserFull } from '$lib/api/users';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IAdminUserRead, IError } from '$lib/types';

export class PageState {
	response = $state<IAdminUserRead | null>(null);
	user = $derived.by(() => {
		if (!this.response) return null;

		const cached = userStore.get(this.response.id);

		return cached
			? {
					...this.response,
					name: cached.name,
					picture: cached.picture
				}
			: this.response;
	});
	loading = $state<boolean>(true);
	error = $state<IError | null>(null);
	currentId = $state<string>('');

	reload = async (id: string) => {
		if (this.currentId === id && this.response) return;
		this.currentId = id;
		this.loading = true;
		this.error = null;

		try {
			const res = await getUserFull(id);
			if (res.status === 200 && res.data) {
				userStore.add([res.data]);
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
