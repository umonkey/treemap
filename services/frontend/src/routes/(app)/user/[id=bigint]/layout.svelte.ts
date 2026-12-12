import { getUser } from '$lib/api/users';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IError, IUserRead } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';

export const USER_CONTEXT_KEY = Symbol('user-layout');

export class UserLayoutState {
	id = $state<string>();
	response = $state<IUserRead>();
	user = $derived.by<IUserRead | undefined>(() => {
		if (!this.response) return undefined;

		const cachedUser = this.id ? userStore.get(this.id) : undefined;

		return {
			...this.response,
			name: cachedUser?.name ?? this.response.name,
			picture: cachedUser?.picture ?? this.response.picture
		};
	});
	loading = $state(false);
	error = $state<IError>();
	statusCode = $state<number>();

	public init = () => {
		return onPageFocus(() => {
			if (this.id && !this.loading) {
				this.reload(this.id, { silent: true });
			}
		});
	};

	public reload = (id: string, options?: { silent?: boolean }) => {
		const silent = options?.silent ?? false;
		this.id = id;
		if (!silent) {
			this.response = undefined;
			this.error = undefined;
			this.statusCode = undefined;
			this.loading = true;
		}

		getUser(id).then((res) => {
			if (this.id !== id) {
				return;
			}

			if (res.status === 200 && res.data) {
				this.statusCode = res.status;
				this.error = undefined;
				this.response = res.data;
				userStore.add([res.data]);
			} else if (!silent) {
				this.statusCode = res.status;
				this.response = undefined;
				this.error = res.error;
				if (res.status !== 404 && res.error) {
					showError(res.error.description);
				}
			}

			if (!silent) {
				this.loading = false;
			}
		});
	};

	public handleClose = async () => {
		if (!this.id) {
			return;
		}

		await goto(routes.home());
	};
}
