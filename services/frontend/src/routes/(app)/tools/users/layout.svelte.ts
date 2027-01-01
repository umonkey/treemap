export const USERS_CONTEXT_KEY = Symbol('users-layout');

export class UsersLayoutState {
	count = $state<number | null>(null);
}
