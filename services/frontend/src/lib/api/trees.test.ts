import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
	downloadSearchTreesCSV,
	downloadSearchTreesGeoJSON,
	getLikedTrees,
	getNewTrees,
	getSearchTreesCSV,
	getSearchTreesGeoJSON,
	getTree,
	getUpdatedTrees
} from './trees';
import { config } from '$lib/env';
import { treeStore } from '$lib/stores/treeStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { ISingleTree, ITree, IUser } from '$lib/types';
import * as client from './client';

vi.mock('./client', () => ({
	request: vi.fn(),
	requestBlob: vi.fn(),
	getAuthHeaders: vi.fn(() => ({ Authorization: 'Bearer test-token' }))
}));

describe('getSearchTreesGeoJSON', () => {
	it('builds a search.geojson URL with the given bounds and query', () => {
		const url = getSearchTreesGeoJSON('liriodendron', 16, { n: 41, e: 45, s: 40, w: 44 });

		expect(url.startsWith(`${config.apiRoot}api/trees/search.geojson?`)).toBe(true);

		const params = new URLSearchParams(url.split('?')[1]);

		expect(params.get('n')).toBe('41');
		expect(params.get('e')).toBe('45');
		expect(params.get('s')).toBe('40');
		expect(params.get('w')).toBe('44');
		expect(params.get('zoom')).toBe('16');
		expect(params.get('search')).toBe('liriodendron');
	});

	it('falls back to world bounds and the default zoom', () => {
		const url = getSearchTreesGeoJSON('');
		const params = new URLSearchParams(url.split('?')[1]);

		expect(url).toContain('api/trees/search.geojson');
		expect(params.get('n')).toBe('90');
		expect(params.get('e')).toBe('180');
		expect(params.get('s')).toBe('-90');
		expect(params.get('w')).toBe('-180');
		expect(params.get('zoom')).toBe('10');
		expect(params.get('search')).toBe('');
	});
});

describe('getSearchTreesCSV', () => {
	it('builds a search.csv URL with the same parameters as GeoJSON', () => {
		const url = getSearchTreesCSV('Oak & Pine', 12, { n: 41, e: 45, s: 40, w: 44 });

		expect(url.startsWith(`${config.apiRoot}api/trees/search.csv?`)).toBe(true);

		const params = new URLSearchParams(url.split('?')[1]);

		expect(params.get('n')).toBe('41');
		expect(params.get('zoom')).toBe('12');
		expect(params.get('search')).toBe('Oak & Pine');
	});
});

describe('downloadSearchTreesGeoJSON', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('requests the search.geojson export as a blob', async () => {
		const mockResponse = { status: 200, data: new Blob(['{}']) };
		vi.mocked(client.requestBlob).mockResolvedValue(mockResponse);

		const res = await downloadSearchTreesGeoJSON('liriodendron', 16, {
			n: 41,
			e: 45,
			s: 40,
			w: 44
		});

		expect(client.requestBlob).toHaveBeenCalledWith(
			'GET',
			'api/trees/search.geojson?n=41&e=45&s=40&w=44&zoom=16&search=liriodendron'
		);
		expect(res).toBe(mockResponse);
	});
});

describe('downloadSearchTreesCSV', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('requests the search.csv export as a blob and encodes the query', async () => {
		const mockResponse = { status: 200, data: new Blob(['id']) };
		vi.mocked(client.requestBlob).mockResolvedValue(mockResponse);

		const res = await downloadSearchTreesCSV('Oak & Pine');

		expect(client.requestBlob).toHaveBeenCalledWith(
			'GET',
			'api/trees/search.csv?n=90&e=180&s=-90&w=-180&zoom=10&search=Oak+%26+Pine'
		);
		expect(res).toBe(mockResponse);
	});
});

describe('getUpdatedTrees', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('sends default limit and omits cursor when not provided', async () => {
		const mockResponse = { status: 200, data: { trees: [], users: [], next_cursor: null } };
		vi.mocked(client.request).mockResolvedValue(mockResponse);

		const res = await getUpdatedTrees();

		expect(client.request).toHaveBeenCalledWith('GET', 'api/trees/updated?limit=10');
		expect(res).toBe(mockResponse);
	});

	it('sends limit and cursor when cursor is non-empty', async () => {
		const mockResponse = { status: 200, data: { trees: [], users: [], next_cursor: '200:2' } };
		vi.mocked(client.request).mockResolvedValue(mockResponse);

		await getUpdatedTrees({ limit: 24, cursor: '100:1' });

		expect(client.request).toHaveBeenCalledWith('GET', 'api/trees/updated?limit=24&cursor=100%3A1');
	});

	it('omits cursor when null or empty string', async () => {
		vi.mocked(client.request).mockResolvedValue({ status: 200, data: { trees: [], users: [] } });

		await getUpdatedTrees({ limit: 5, cursor: null });
		expect(client.request).toHaveBeenCalledWith('GET', 'api/trees/updated?limit=5');

		await getUpdatedTrees({ limit: 5, cursor: '' });
		expect(client.request).toHaveBeenCalledWith('GET', 'api/trees/updated?limit=5');
	});
});

describe('getLikedTrees', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('sends default limit, auth headers, and omits cursor when not provided', async () => {
		const mockResponse = { status: 200, data: { trees: [], users: [], next_cursor: null } };
		vi.mocked(client.request).mockResolvedValue(mockResponse);

		const res = await getLikedTrees();

		expect(client.request).toHaveBeenCalledWith('GET', 'api/trees/liked?limit=10', {
			headers: { Authorization: 'Bearer test-token' }
		});
		expect(res).toBe(mockResponse);
	});

	it('sends limit and cursor when cursor is non-empty', async () => {
		const mockResponse = { status: 200, data: { trees: [], users: [], next_cursor: '300:3' } };
		vi.mocked(client.request).mockResolvedValue(mockResponse);

		await getLikedTrees({ limit: 24, cursor: '150:4' });

		expect(client.request).toHaveBeenCalledWith('GET', 'api/trees/liked?limit=24&cursor=150%3A4', {
			headers: { Authorization: 'Bearer test-token' }
		});
	});
});

describe('getTree store population & SWR', () => {
	const mockUser: IUser = {
		id: 'u1',
		name: 'Alice',
		email: 'alice@example.com',
		picture: '',
		trees_count: 1,
		comments_count: 0,
		files_count: 0,
		last_active_at: 100
	};

	const mockTree = {
		id: 't1',
		lat: 40.1,
		lon: 44.5,
		species: 'Oak',
		users: [mockUser]
	} as unknown as ISingleTree;

	beforeEach(() => {
		vi.clearAllMocks();
		treeStore.clear();
		userStore.clear();
	});

	it('always fetches from network even when cached and updates stores', async () => {
		treeStore.add([{ id: 't1', species: 'Old Species' } as unknown as ITree]);
		vi.mocked(client.request).mockResolvedValue({ status: 200, data: mockTree });

		const res = await getTree('t1');

		expect(client.request).toHaveBeenCalledWith('GET', 'api/trees/t1');
		expect(res.status).toBe(200);
		expect(treeStore.get('t1')?.species).toBe('Oak');
		expect(userStore.get('u1')?.name).toBe('Alice');
	});

	it('populates treeStore and userStore in getNewTrees', async () => {
		const listTree = { id: 't2', species: 'Pine' } as unknown as ITree;
		vi.mocked(client.request).mockResolvedValue({
			status: 200,
			data: { trees: [listTree], users: [mockUser] }
		});

		await getNewTrees();

		expect(treeStore.get('t2')?.species).toBe('Pine');
		expect(userStore.get('u1')?.name).toBe('Alice');
	});
});
