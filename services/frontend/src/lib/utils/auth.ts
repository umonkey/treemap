import { verifyToken } from '$lib/api/users';
import { authStore } from '$lib/stores/authStore.svelte';

export const validateStoredToken = async () => {
	const auth = authStore.value;

	if (auth === undefined) {
		console.debug('[auth] Not authenticated.');
		return;
	}

	if (auth.token === undefined) {
		console.debug('[auth] No auth token stored.');
		authStore.set(undefined);
		return;
	}

	console.debug('[auth] Validating stored auth token...', auth.token);

	const res = await verifyToken(auth.token);

	if (res.status === 401) {
		console.info('[auth] Token expired.');
		authStore.set(undefined);
		return;
	}

	console.debug('[auth] Token is OK.');
};
