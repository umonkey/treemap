import { getUsers } from '$lib/api/users';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IAdminUserRead, IError } from '$lib/types';

export class PageState {
	entries = $state<IAdminUserRead[]>([]);
	query = $state<string>('');
	users = $derived(
		this.entries.map((entry) => {
			const cached = userStore.get(entry.id);

			return cached
				? {
						...entry,
						name: cached.name,
						picture: cached.picture
					}
				: entry;
		})
	);
	filteredUsers = $derived.by(() => {
		const query = this.query.trim().toLowerCase();

		if (!query) {
			return this.users;
		}

		return this.users.filter(
			(user) =>
				user.name.toLowerCase().includes(query) ||
				user.email.toLowerCase().includes(query) ||
				(user.roles || []).some((role) => role.toLowerCase().includes(query))
		);
	});
	loading = $state<boolean>(true);
	error = $state<IError | null>(null);

	reload = async () => {
		this.loading = true;
		this.error = null;

		try {
			const res = await getUsers();
			if (res.status === 200 && res.data) {
				userStore.add(res.data.users);
				this.entries = res.data.users;
			} else {
				this.error = res.error || {
					code: 'load_failed',
					description: `Error ${res.status} loading users.`
				};
			}
		} catch (err) {
			console.error('Failed to reload users:', err);
			this.error = { code: 'exception', description: 'Failed to reload users.' };
		} finally {
			this.loading = false;
		}
	};
}
