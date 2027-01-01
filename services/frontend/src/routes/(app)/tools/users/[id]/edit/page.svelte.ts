import { getUserFull, updateUser } from '$lib/api/users';
import { showError } from '$lib/errors';
import { userStore } from '$lib/stores/userStore.svelte';
import { goto } from '$app/navigation';
import type { IAdminUserRead, IError } from '$lib/types';

export class PageState {
	currentId = $state<string>('');
	response = $state<IAdminUserRead | null>(null);
	user = $derived(this.response);
	loading = $state<boolean>(true);
	saving = $state<boolean>(false);
	error = $state<IError | null>(null);

	// Form state
	name = $state<string>('');

	reload = async (id: string) => {
		if (this.currentId === id && this.user) return;
		this.currentId = id;
		this.loading = true;
		this.error = null;

		try {
			const res = await getUserFull(id);
			if (res.status === 200 && res.data) {
				userStore.add([res.data]);
				this.response = res.data;
				this.name = res.data.name;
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

	handleSave = async () => {
		const user = this.user;
		if (!user) return;
		this.saving = true;

		try {
			const res = await updateUser(user.id, { name: this.name });
			if (res.status >= 200 && res.status < 300) {
				userStore.update(user.id, (current) => ({ ...current, name: this.name }));
				this.response = { ...user, name: this.name };
				goto('/tools/users');
			} else {
				showError(res.error?.description || `Error ${res.status} updating user.`);
			}
		} catch (err) {
			console.error('Failed to update user:', err);
			showError('Failed to update user.');
		} finally {
			this.saving = false;
		}
	};
}
