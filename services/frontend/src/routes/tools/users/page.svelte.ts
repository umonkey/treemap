import { createUser, getUsers } from '$lib/api/users';
import { showError } from '$lib/errors';
import type { IUserWithRights, IError } from '$lib/types';
import { locale } from './lang';

export class PageState {
	users = $state<IUserWithRights[]>([]);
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
				this.users = res.data.users;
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
