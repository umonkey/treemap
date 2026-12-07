import { createMcpToken, deleteMcpToken, listMcpTokens } from '$lib/api/mcp';
import { config } from '$lib/env';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$lib/api/mcp', () => ({
	createMcpToken: vi.fn(),
	deleteMcpToken: vi.fn(),
	listMcpTokens: vi.fn()
}));

const mockedList = vi.mocked(listMcpTokens);
const mockedCreate = vi.mocked(createMcpToken);
const mockedDelete = vi.mocked(deleteMcpToken);

const token = {
	id: '10',
	name: 'Gemini agent',
	hint: 'abc...xyz',
	created_at: 1740304662,
	last_used_at: null,
	request_count: 3,
	expired: false
};

describe('MCP server PageState', () => {
	beforeEach(() => {
		mockedList.mockReset();
		mockedCreate.mockReset();
		mockedDelete.mockReset();
	});

	it('reload maps the token list', async () => {
		mockedList.mockResolvedValueOnce({ status: 200, data: { tokens: [token] } });

		const pageState = new PageState();

		await pageState.reload();

		expect(pageState.loading).toBe(false);
		expect(pageState.error).toBeNull();
		expect(pageState.tokens).toEqual([token]);
	});

	it('create sets the one-time URL from the returned token', async () => {
		mockedCreate.mockResolvedValueOnce({
			status: 201,
			data: {
				id: '11',
				name: 'Gemini agent',
				hint: 'abc...xyz',
				token: 'token-123',
				created_at: 1740304662
			}
		});
		mockedList.mockResolvedValueOnce({ status: 200, data: { tokens: [] } });

		const pageState = new PageState();
		pageState.name = '  Gemini agent  ';

		await pageState.create();

		expect(mockedCreate).toHaveBeenCalledWith('Gemini agent');
		expect(pageState.createdUrl).toBe(`${config.apiRoot.replace(/\/+$/, '')}/mcp/token-123`);
		expect(pageState.name).toBe('');
		expect(pageState.creating).toBe(false);
		expect(mockedList).toHaveBeenCalledTimes(1);
	});

	it('delete calls the API and reloads', async () => {
		mockedDelete.mockResolvedValueOnce({ status: 204 });
		mockedList.mockResolvedValueOnce({ status: 200, data: { tokens: [] } });

		const pageState = new PageState();

		await pageState.remove('10');

		expect(mockedDelete).toHaveBeenCalledWith('10');
		expect(mockedList).toHaveBeenCalledTimes(1);
		expect(pageState.deletingId).toBeNull();
	});
});
