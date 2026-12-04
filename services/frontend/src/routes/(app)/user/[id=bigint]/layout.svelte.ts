import { getUser } from '$lib/api/users';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import { addUsers } from '$lib/stores/userStore';
import type { IError, IUserWithRights } from '$lib/types';

export const USER_CONTEXT_KEY = Symbol('user-layout');

export class UserLayoutState {
	id = $state<string>();
	userWithRights = $state<IUserWithRights>();
	loading = $state(false);
	error = $state<IError>();
	statusCode = $state<number>();
	query = $state<string>('');

	public reload = (id: string) => {
		this.id = id;
		this.error = undefined;
		this.statusCode = undefined;
		this.loading = true;

		getUser(id).then((res) => {
			if (this.id !== id) {
				return;
			}

			this.statusCode = res.status;

			if (res.status === 200 && res.data) {
				this.userWithRights = res.data;
				addUsers([res.data.user]);
			} else {
				this.userWithRights = undefined;
				this.error = res.error;
				if (res.status !== 404 && res.error) {
					showError(res.error.description);
				}
			}
			this.loading = false;
		});
	};

	public handleInput = (value: string) => {
		this.query = value;
	};

	public handleSearch = async (value: string) => {
		await goto(routes.searchQuery(value));
	};

	public handleClose = async (isRoot: boolean) => {
		if (!this.id) {
			return;
		}

		await goto(isRoot ? routes.home() : routes.userDetails(this.id));
	};
}
