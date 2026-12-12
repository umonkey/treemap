import { createUser, getUsers } from '$lib/api/users';
import { showError } from '$lib/errors';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IAdminUserRead, IError } from '$lib/types';
import { locale } from './lang';

export class PageState {
	entries = $state<IAdminUserRead[]>([]);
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
	loading = $state<boolean>(true);
	error = $state<IError | null>(null);

	inviteEmail = $state<string>('');
	inviteName = $state<string>('');
	inviteRole = $state<string>('user');
	inviting = $state<boolean>(false);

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

	invite = async () => {
		const email = this.inviteEmail.trim();
		if (!email) {
			showError(locale.emailRequired());
			return;
		}

		const name = this.inviteName.trim();

		this.inviting = true;
		try {
			const res = await createUser({
				email,
				name: name || null,
				role: this.inviteRole
			});

			if (res.status >= 200 && res.status < 300) {
				this.inviteEmail = '';
				this.inviteName = '';
				this.inviteRole = 'user';
				await this.reload();
			} else {
				showError(res.error?.description || `Error ${res.status} adding user.`);
			}
		} catch (err) {
			console.error('Failed to add user:', err);
			showError('Failed to add user.');
		} finally {
			this.inviting = false;
		}
	};
}
