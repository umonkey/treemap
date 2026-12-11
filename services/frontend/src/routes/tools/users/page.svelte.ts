import { createUser, getUsers } from '$lib/api/users';
import { showError } from '$lib/errors';
import { addUsers, getUser as getCachedUser } from '$lib/stores/userStore.svelte';
import type { IUserWithRights, IError } from '$lib/types';
import { locale } from './lang';

export class PageState {
	entries = $state<IUserWithRights[]>([]);
	users = $derived(
		this.entries.map((entry) => ({
			...entry,
			user: getCachedUser(entry.user.id) ?? entry.user
		}))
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
				addUsers(res.data.users.map((entry) => entry.user));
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
