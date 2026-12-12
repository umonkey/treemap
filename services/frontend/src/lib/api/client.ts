import { untrack } from 'svelte';
import { config } from '$lib/env';
import { authStore } from '$lib/stores/authStore.svelte';
import type { IRawError, IResponse } from '$lib/types';
import { Response } from '$lib/types_response';
import { recordRequestDuration } from '$lib/utils/network';

async function send<T>(
	method: string,
	path: string,
	options?: RequestInit,
	parse: (response: Awaited<ReturnType<typeof fetch>>) => Promise<T> = (response) => response.json()
): Promise<IResponse<T>> {
	const root = config.apiRoot;
	const start = performance.now();

	try {
		const headers = new Headers(getAuthHeaders());
		if (options?.headers) {
			new Headers(options.headers).forEach((value, key) => {
				headers.set(key, value);
			});
		}

		const request = new Request(root + path, {
			method,
			...options,
			headers
		});

		const response = await fetch(request);

		if (response.status === 204 || (method.toUpperCase() === 'HEAD' && response.status < 400)) {
			return {
				status: response.status,
				data: undefined,
				error: undefined
			};
		}

		if (response.status >= 400) {
			let errorObj = {
				code: 'http_error',
				description: response.statusText || `HTTP error ${response.status}`
			};

			try {
				const err: IRawError = await response.json();
				if (err?.error) {
					errorObj = err.error;
				}
			} catch {
				// Non-JSON response body (e.g., HTML error page from gateway)
			}

			return {
				status: response.status,
				data: undefined,
				error: errorObj
			};
		}

		return {
			status: response.status,
			data: await parse(response),
			error: undefined
		};
		// eslint-disable-next-line @typescript-eslint/no-explicit-any
	} catch (e: any) {
		const duration = Math.round(performance.now() - start);

		console.warn(`[api] Sent ${method} to /${path} in ${duration} ms`, e);

		return {
			status: 500,
			data: undefined,
			error: {
				code: 'network_error',
				description: (e as unknown as Error).message
			}
		};
	} finally {
		recordRequestDuration((performance.now() - start) / 1000);
	}
}

export async function request<T>(
	method: string,
	path: string,
	options?: RequestInit
): Promise<IResponse<T>> {
	return send<T>(method, path, options);
}

export async function requestBlob(
	method: string,
	path: string,
	options?: RequestInit
): Promise<IResponse<Blob>> {
	return send<Blob>(method, path, options, (response) => response.blob());
}

// Request construction must not subscribe the caller's effect to auth state,
// or every API-calling effect refetches when the stored token is validated.
export function getAuthHeaders(): HeadersInit {
	return untrack((): HeadersInit => {
		if (authStore.isAuthenticated) {
			const token = authStore.value?.token;

			if (token) {
				return {
					Authorization: `Bearer ${token}`
				};
			}
		}

		return {};
	});
}

export const unwrap = <T>(res: IResponse<T>): Response<T> => {
	return new Response<T>(res.status, res.data, res.error);
};
