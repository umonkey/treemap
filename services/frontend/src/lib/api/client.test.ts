import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';
import { request, requestBlob } from './client';
import { authStore } from '$lib/stores/authStore.svelte';
import { recordRequestDuration } from '$lib/utils/network';

vi.mock('$lib/utils/network', () => ({
	recordRequestDuration: vi.fn()
}));

describe('API Client request', () => {
	const originalFetch = global.fetch;
	const originalWarn = console.warn;

	beforeEach(() => {
		vi.stubGlobal('fetch', vi.fn());
		console.warn = vi.fn();
	});

	afterEach(() => {
		authStore.set(undefined);
		global.fetch = originalFetch;
		console.warn = originalWarn;
		vi.restoreAllMocks();
	});

	it('should handle successful JSON responses', async () => {
		const mockResponse = {
			ok: true,
			status: 200,
			json: async () => ({ message: 'success' })
		};
		vi.mocked(fetch).mockResolvedValueOnce(mockResponse as unknown as Response);

		const res = await request<{ message: string }>('GET', 'api/test');

		expect(res.status).toBe(200);
		expect(res.data).toEqual({ message: 'success' });
		expect(res.error).toBeUndefined();
		expect(recordRequestDuration).toHaveBeenCalledTimes(1);
	});

	it('should handle 204 No Content responses', async () => {
		const mockResponse = {
			ok: true,
			status: 204
		};
		vi.mocked(fetch).mockResolvedValueOnce(mockResponse as unknown as Response);

		const res = await request<void>('DELETE', 'api/test/1');

		expect(res.status).toBe(204);
		expect(res.data).toBeUndefined();
		expect(res.error).toBeUndefined();
	});

	it('should handle 402/400 JSON error responses', async () => {
		const mockResponse = {
			ok: false,
			status: 400,
			json: async () => ({
				error: {
					code: 'bad_request',
					description: 'Invalid input'
				}
			})
		};
		vi.mocked(fetch).mockResolvedValueOnce(mockResponse as unknown as Response);

		const res = await request<void>('POST', 'api/test');

		expect(res.status).toBe(400);
		expect(res.data).toBeUndefined();
		expect(res.error).toEqual({
			code: 'bad_request',
			description: 'Invalid input'
		});
	});

	it('should handle non-JSON error responses (e.g. HTML 502 Bad Gateway)', async () => {
		const mockResponse = {
			ok: false,
			status: 502,
			statusText: 'Bad Gateway',
			json: async () => {
				throw new SyntaxError('Unexpected token < in JSON at position 0');
			}
		};
		vi.mocked(fetch).mockResolvedValueOnce(mockResponse as unknown as Response);

		const res = await request<void>('GET', 'api/test');

		expect(res.status).toBe(502);
		expect(res.data).toBeUndefined();
		expect(res.error).toEqual({
			code: 'http_error',
			description: 'Bad Gateway'
		});
	});

	it('should handle network fetch errors and log via console.warn', async () => {
		vi.mocked(fetch).mockRejectedValueOnce(new TypeError('Load failed'));

		const res = await request<void>('GET', 'api/test');

		expect(res.status).toBe(500);
		expect(res.data).toBeUndefined();
		expect(res.error).toEqual({
			code: 'network_error',
			description: 'Load failed'
		});
		expect(console.warn).toHaveBeenCalledTimes(1);
		expect(recordRequestDuration).toHaveBeenCalledTimes(1);
	});

	it('should attach Authorization header when authenticated and preserve custom headers', async () => {
		authStore.set({
			token: 'my-jwt-token',
			user: {
				id: '1',
				name: 'Alice',
				email: 'alice@example.com',
				picture: '',
				trees_count: 0,
				comments_count: 0,
				files_count: 0,
				last_active_at: 0
			},
			roles: [],
			permissions: []
		});

		const mockResponse = {
			ok: true,
			status: 200,
			json: async () => ({ ok: true })
		};
		vi.mocked(fetch).mockResolvedValueOnce(mockResponse as unknown as Response);

		await request<{ ok: boolean }>('POST', 'api/test', {
			headers: { 'Content-Type': 'application/json' },
			body: '{}'
		});

		const sentRequest = vi.mocked(fetch).mock.calls[0][0] as Request;
		expect(sentRequest.headers.get('Authorization')).toBe('Bearer my-jwt-token');
		expect(sentRequest.headers.get('Content-Type')).toBe('application/json');
	});
});

describe('API Client requestBlob', () => {
	const originalFetch = global.fetch;
	const originalWarn = console.warn;

	beforeEach(() => {
		vi.stubGlobal('fetch', vi.fn());
		console.warn = vi.fn();
	});

	afterEach(() => {
		authStore.set(undefined);
		global.fetch = originalFetch;
		console.warn = originalWarn;
		vi.restoreAllMocks();
	});

	it('should return the response body as a Blob', async () => {
		const blob = new Blob(['{"type":"FeatureCollection"}'], { type: 'application/geo+json' });
		const mockResponse = {
			ok: true,
			status: 200,
			blob: async () => blob
		};
		vi.mocked(fetch).mockResolvedValueOnce(mockResponse as unknown as Response);

		const res = await requestBlob('GET', 'api/trees/search.geojson?search=liriodendron');

		expect(res.status).toBe(200);
		expect(res.data).toBe(blob);
		expect(res.error).toBeUndefined();
		expect(recordRequestDuration).toHaveBeenCalledTimes(1);

		const sentRequest = vi.mocked(fetch).mock.calls[0][0] as Request;
		expect(sentRequest.method).toBe('GET');
		expect(sentRequest.url).toContain('api/trees/search.geojson?search=liriodendron');
	});

	it('should parse a JSON error body for HTTP errors', async () => {
		const mockResponse = {
			ok: false,
			status: 403,
			json: async () => ({
				error: {
					code: 'origin_required',
					description: 'Origin header is required to identify the instance.'
				}
			})
		};
		vi.mocked(fetch).mockResolvedValueOnce(mockResponse as unknown as Response);

		const res = await requestBlob('GET', 'api/trees/search.geojson');

		expect(res.status).toBe(403);
		expect(res.data).toBeUndefined();
		expect(res.error).toEqual({
			code: 'origin_required',
			description: 'Origin header is required to identify the instance.'
		});
	});
});
