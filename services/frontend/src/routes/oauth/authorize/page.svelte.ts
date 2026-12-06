import { request } from '$lib/api/client';
import { locale } from './lang';

export interface OAuthParams {
	clientId: string;
	redirectUri: string;
	codeChallenge: string;
	codeChallengeMethod: string;
	state?: string;
	scope: string;
}

interface OAuthApproveResponse {
	code: string;
	redirect_uri: string;
	state?: string;
}

const UNSAFE_PROTOCOLS = new Set(['javascript:', 'data:', 'vbscript:']);

const parseRedirectUrl = (raw: string | null): URL | null => {
	if (!raw) return null;
	try {
		const url = new URL(raw);
		if (UNSAFE_PROTOCOLS.has(url.protocol.toLowerCase())) {
			return null;
		}
		return url;
	} catch {
		return null;
	}
};

export class PageState {
	params = $state<OAuthParams | null>(null);
	invalid = $state<boolean>(false);
	submitting = $state<boolean>(false);
	error = $state<string | null>(null);
	redirect = $state<string | null>(null);

	init = (searchParams: URLSearchParams): void => {
		const clientId = searchParams.get('client_id')?.trim() ?? '';
		const redirectUri = searchParams.get('redirect_uri')?.trim() ?? '';
		const responseType = searchParams.get('response_type')?.trim() ?? '';
		const codeChallenge = searchParams.get('code_challenge')?.trim() ?? '';
		const codeChallengeMethod = searchParams.get('code_challenge_method')?.trim() ?? '';
		const state = searchParams.get('state')?.trim() || undefined;
		const scope = searchParams.get('scope')?.trim() || 'mcp:read';

		const validRedirect = parseRedirectUrl(redirectUri);
		const validResponseType = !responseType || responseType === 'code';
		const validMethod = !codeChallengeMethod || codeChallengeMethod === 'S256';

		if (!clientId || !validRedirect || !validResponseType || !codeChallenge || !validMethod) {
			this.invalid = true;
			this.params = null;
			this.error = locale.invalidRequest();
			return;
		}

		this.invalid = false;
		this.error = null;
		this.params = {
			clientId,
			redirectUri,
			codeChallenge,
			codeChallengeMethod: codeChallengeMethod || 'S256',
			state,
			scope
		};
	};

	approve = async (): Promise<void> => {
		if (!this.params || this.submitting) return;

		this.submitting = true;
		this.error = null;

		try {
			const res = await request<OAuthApproveResponse>('POST', 'api/oauth/approve', {
				body: JSON.stringify({
					client_id: this.params.clientId,
					redirect_uri: this.params.redirectUri,
					code_challenge: this.params.codeChallenge,
					code_challenge_method: this.params.codeChallengeMethod,
					...(this.params.state ? { state: this.params.state } : {}),
					scope: this.params.scope
				}),
				headers: {
					'Content-Type': 'application/json'
				}
			});

			if (res.status === 200 && res.data) {
				const target = parseRedirectUrl(res.data.redirect_uri);
				if (!target) {
					this.error = locale.invalidRequest();
					return;
				}
				target.searchParams.set('code', res.data.code);
				if (res.data.state) {
					target.searchParams.set('state', res.data.state);
				}
				this.redirect = target.toString();
			} else {
				this.error = locale.approveFailed(res.error?.description ?? String(res.status));
			}
		} catch (e) {
			const message = e instanceof Error ? e.message : String(e);
			this.error = locale.approveFailed(message);
		} finally {
			this.submitting = false;
		}
	};

	deny = (): void => {
		if (this.params) {
			const target = parseRedirectUrl(this.params.redirectUri);
			if (target) {
				target.searchParams.set('error', 'access_denied');
				if (this.params.state) {
					target.searchParams.set('state', this.params.state);
				}
				this.redirect = target.toString();
				return;
			}
		}

		this.error = locale.deniedError();
	};
}
