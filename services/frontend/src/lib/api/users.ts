import type {
	ICommentList,
	ICreateUserRequest,
	IHeatMapList,
	ILikeList,
	IMeResponse,
	IResponse,
	IUser,
	IUserFileList,
	IUserHistoryList,
	IUserList,
	IUserWithRights
} from '$lib/types';
import { authStore } from '$lib/stores/authStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import { getAuthHeaders, request } from './client';

export async function getMe(): Promise<IResponse<IMeResponse>> {
	const res = await request<IMeResponse>('GET', 'api/me', {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status === 200 && res.data) {
		const data = res.data;
		authStore.update((state) => {
			if (state) {
				return {
					...state,
					user: data.user,
					roles: data.roles || [],
					permissions: data.permissions || []
				};
			}
			return state;
		});
	}

	return res;
}

export async function verifyToken(token: string): Promise<IResponse<IMeResponse>> {
	const res = await request<IMeResponse>('GET', 'api/me', {
		headers: {
			'Content-Type': 'application/json',
			Authorization: `Bearer ${token}`
		}
	});

	if (res.status === 200 && res.data) {
		const data = res.data;
		authStore.update((state) => {
			if (state && state.token === token) {
				return {
					...state,
					user: data.user,
					roles: data.roles || [],
					permissions: data.permissions || []
				};
			}
			return state;
		});
	}

	return res;
}

// Update user's display name and profile picture.
export async function updateSettings({
	name = null,
	picture = null
}: {
	name?: string | null;
	picture?: string | null;
} = {}): Promise<IResponse<void>> {
	const body: Record<string, string> = {};
	if (name !== null) body.name = name;
	if (picture !== null) body.picture = picture;

	const res = await request<void>('PATCH', 'api/settings', {
		body: JSON.stringify(body),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status === 204) {
		authStore.update((state) => {
			if (state) {
				return {
					...state,
					user: {
						...state.user,
						...(name !== null ? { name } : {}),
						...(picture !== null ? { picture } : {})
					}
				};
			}
			return state;
		});
	}

	return res;
}

export async function getMeLikes(): Promise<IResponse<ILikeList>> {
	return await request('GET', 'api/me/likes', {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

export async function getUsers(): Promise<IResponse<IUserList>> {
	const res = await request<IUserList>('GET', 'api/users', {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status === 200 && res.data) {
		userStore.add(res.data.users.map((entry) => entry.user));
	}

	return res;
}

export async function getUser(id: string): Promise<IResponse<IUserWithRights>> {
	const res = await request<IUserWithRights>('GET', `api/users/${id}`, {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status === 200 && res.data) {
		userStore.add([res.data.user]);
	}

	return res;
}

export async function createUser(props: ICreateUserRequest): Promise<IResponse<IUserWithRights>> {
	const res = await request<IUserWithRights>('POST', 'api/users', {
		body: JSON.stringify(props),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});

	if (res.status >= 200 && res.status < 300 && res.data) {
		userStore.add([res.data.user]);
	}

	return res;
}

export async function updateUser(id: string, props: Partial<IUser>): Promise<IResponse<void>> {
	return await request('PATCH', `api/users/${id}`, {
		body: JSON.stringify(props),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

export async function getUserHeatMap(id: string): Promise<IResponse<IHeatMapList>> {
	return await request('GET', `api/users/${id}/heatmap`);
}

const getUserFeed = async <T>(
	path: string,
	cursor?: string | null,
	limit?: number
): Promise<IResponse<T>> => {
	const params = new URLSearchParams();
	if (cursor) {
		params.set('cursor', cursor);
	}
	if (limit !== undefined) {
		params.set('limit', limit.toString());
	}
	const query = params.toString();
	const url = query ? `${path}?${query}` : path;

	return await request('GET', url, {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
};

export async function getUserFiles(
	id: string,
	cursor?: string | null,
	limit?: number
): Promise<IResponse<IUserFileList>> {
	return await getUserFeed(`api/users/${id}/files`, cursor, limit);
}

export async function getUserComments(
	id: string,
	cursor?: string | null,
	limit?: number
): Promise<IResponse<ICommentList>> {
	return await getUserFeed(`api/users/${id}/comments`, cursor, limit);
}

export async function getUserHistory(
	id: string,
	cursor?: string | null,
	limit?: number
): Promise<IResponse<IUserHistoryList>> {
	return await getUserFeed(`api/users/${id}/history`, cursor, limit);
}
