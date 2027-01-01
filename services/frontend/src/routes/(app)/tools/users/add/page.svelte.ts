import { goto } from '$app/navigation';
import { createUser } from '$lib/api/users';
import { showError } from '$lib/errors';
import { locale } from '../lang';

export class PageState {
	email = $state<string>('');
	name = $state<string>('');
	role = $state<string>('user');
	inviting = $state<boolean>(false);

	invite = async () => {
		const email = this.email.trim();
		if (!email) {
			showError(locale.emailRequired());
			return;
		}

		const name = this.name.trim();

		this.inviting = true;
		try {
			const res = await createUser({
				email,
				name: name || null,
				role: this.role
			});

			if (res.status >= 200 && res.status < 300) {
				goto('/tools/users');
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
