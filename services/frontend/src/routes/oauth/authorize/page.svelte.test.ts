import { request } from '$lib/api/client';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$lib/api/client', () => ({
	request: vi.fn()
}));

const mockedRequest = vi.mocked(request);

const validSearchParams = () =>
	new URLSearchParams({
		client_id: 'client-jwt',
		redirect_uri: 'http://127.0.0.1:4321/callback',
		response_type: 'code',
		code_challenge: 'abc123challenge',
		code_challenge_method: 'S256',
		state: 'xyz-state',
		scope: 'mcp:read'
	});

describe('oauth authorize PageState', () => {
	beforeEach(() => {
		mockedRequest.mockReset();
	});

	it('parses valid OAuth query parameters', () => {
		const pageState = new PageState();

		pageState.init(validSearchParams());

		expect(pageState.invalid).toBe(false);
		expect(pageState.error).toBeNull();
		expect(pageState.params).toEqual({
			clientId: 'client-jwt',
			redirectUri: 'http://127.0.0.1:4321/callback',
			codeChallenge: 'abc123challenge',
			codeChallengeMethod: 'S256',
			state: 'xyz-state',
			scope: 'mcp:read'
		});
	});

	it('defaults scope to mcp:read and code_challenge_method to S256 when omitted', () => {
		const pageState = new PageState();
		const params = new URLSearchParams({
			client_id: 'client-jwt',
			redirect_uri: 'http://127.0.0.1:4321/callback',
			code_challenge: 'abc123challenge'
		});

		pageState.init(params);

		expect(pageState.invalid).toBe(false);
		expect(pageState.params).toEqual({
			clientId: 'client-jwt',
			redirectUri: 'http://127.0.0.1:4321/callback',
			codeChallenge: 'abc123challenge',
			codeChallengeMethod: 'S256',
			state: undefined,
			scope: 'mcp:read'
		});
	});

	it('marks invalid when required parameters are missing or unsafe', () => {
		const missingClient = new PageState();
		missingClient.init(
			new URLSearchParams({ redirect_uri: 'http://127.0.0.1/cb', code_challenge: 'c' })
		);
		expect(missingClient.invalid).toBe(true);
		expect(missingClient.params).toBeNull();
		expect(missingClient.error).toBeTruthy();

		const badMethod = new PageState();
		const p1 = validSearchParams();
		p1.set('code_challenge_method', 'plain');
		badMethod.init(p1);
		expect(badMethod.invalid).toBe(true);

		const badResponseType = new PageState();
		const p2 = validSearchParams();
		p2.set('response_type', 'token');
		badResponseType.init(p2);
		expect(badResponseType.invalid).toBe(true);

		const unsafeRedirect = new PageState();
		const p3 = validSearchParams();
		p3.set('redirect_uri', 'javascript:alert(1)');
		unsafeRedirect.init(p3);
		expect(unsafeRedirect.invalid).toBe(true);
	});

	it('calls POST api/oauth/approve and sets redirect with code and state', async () => {
		mockedRequest.mockResolvedValueOnce({
			status: 200,
			data: {
				code: 'auth-code-123',
				redirect_uri: 'http://127.0.0.1:4321/callback?existing=1',
				state: 'xyz-state'
			}
		});

		const pageState = new PageState();
		pageState.init(validSearchParams());

		await pageState.approve();

		expect(mockedRequest).toHaveBeenCalledWith('POST', 'api/oauth/approve', {
			body: JSON.stringify({
				client_id: 'client-jwt',
				redirect_uri: 'http://127.0.0.1:4321/callback',
				code_challenge: 'abc123challenge',
				code_challenge_method: 'S256',
				state: 'xyz-state',
				scope: 'mcp:read'
			}),
			headers: {
				'Content-Type': 'application/json'
			}
		});
		expect(pageState.submitting).toBe(false);
		expect(pageState.error).toBeNull();
		expect(pageState.redirect).toBe(
			'http://127.0.0.1:4321/callback?existing=1&code=auth-code-123&state=xyz-state'
		);
	});

	it('sets error when approve returns non-200', async () => {
		mockedRequest.mockResolvedValueOnce({
			status: 403,
			error: { code: 'Forbidden', description: 'Access denied' }
		});

		const pageState = new PageState();
		pageState.init(validSearchParams());

		await pageState.approve();

		expect(pageState.submitting).toBe(false);
		expect(pageState.redirect).toBeNull();
		expect(pageState.error).toContain('Access denied');
	});

	it('sets error when approve throws', async () => {
		mockedRequest.mockRejectedValueOnce(new Error('Network down'));

		const pageState = new PageState();
		pageState.init(validSearchParams());

		await pageState.approve();

		expect(pageState.submitting).toBe(false);
		expect(pageState.redirect).toBeNull();
		expect(pageState.error).toContain('Network down');
	});

	it('redirects with error=access_denied and state on deny', () => {
		const pageState = new PageState();
		pageState.init(validSearchParams());

		pageState.deny();

		expect(pageState.redirect).toBe(
			'http://127.0.0.1:4321/callback?error=access_denied&state=xyz-state'
		);
	});

	it('sets error on deny when params are invalid', () => {
		const pageState = new PageState();
		pageState.init(new URLSearchParams());

		pageState.deny();

		expect(pageState.redirect).toBeNull();
		expect(pageState.error).toBeTruthy();
	});
});
