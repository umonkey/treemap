import type { IMcpTokenCreated, IMcpTokenList, IResponse } from '$lib/types';
import { getAuthHeaders, request } from './client';

export async function listMcpTokens(): Promise<IResponse<IMcpTokenList>> {
	return await request<IMcpTokenList>('GET', 'api/mcp/tokens', {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

export async function createMcpToken(name: string): Promise<IResponse<IMcpTokenCreated>> {
	return await request<IMcpTokenCreated>('POST', 'api/mcp/tokens', {
		body: JSON.stringify({ name }),
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}

export async function deleteMcpToken(id: string): Promise<IResponse<void>> {
	return await request<void>('DELETE', `api/mcp/tokens/${id}`, {
		headers: {
			'Content-Type': 'application/json',
			...getAuthHeaders()
		}
	});
}
