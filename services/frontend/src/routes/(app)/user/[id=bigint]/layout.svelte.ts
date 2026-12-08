import { getUser } from '$lib/api/users';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { addUsers } from '$lib/stores/userStore';
import type { IError, IUserWithRights } from '$lib/types';
import { onPageFocus } from '$lib/utils/onPageFocus';

export const USER_CONTEXT_KEY = Symbol('user-layout');

export class UserLayoutState {
	id = $state<string>();
	userWithRights = $state<IUserWithRights>();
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
				this.userWithRights = res.data;
				addUsers([res.data.user]);
			} else if (!silent) {
				this.statusCode = res.status;
				this.userWithRights = undefined;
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

	public handleClose = async (isRoot: boolean) => {
		if (!this.id) {
			return;
		}

		await goto(isRoot ? routes.home() : routes.userDetails(this.id));
	};
}
