import { createMcpToken, deleteMcpToken, listMcpTokens } from '$lib/api/mcp';
import { config } from '$lib/env';
import type { IError, IMcpToken } from '$lib/types';
import { locale } from './lang';

export class PageState {
	tokens = $state<IMcpToken[]>([]);
	loading = $state<boolean>(true);
	error = $state<IError | null>(null);

	name = $state<string>('');
	creating = $state<boolean>(false);

	createdUrl = $state<string | null>(null);
	copied = $state<boolean>(false);

	deletingId = $state<string | null>(null);

	reload = async () => {
		this.loading = true;
		this.error = null;

		try {
			const res = await listMcpTokens();
			if (res.status === 200 && res.data) {
				this.tokens = res.data.tokens;
			} else {
				this.error = {
					code: 'load_failed',
					description: locale.errorLoad(res.error?.description ?? String(res.status))
				};
			}
		} catch (err) {
			console.error('Failed to reload MCP tokens:', err);
			this.error = {
				code: 'exception',
				description: locale.errorLoad(err instanceof Error ? err.message : String(err))
			};
		} finally {
			this.loading = false;
		}
	};

	create = async () => {
		const name = this.name.trim();
		if (!name || this.creating) return;

		this.creating = true;
		this.error = null;

		try {
			const res = await createMcpToken(name);
			if (res.status === 201 && res.data) {
				this.createdUrl = config.apiRoot.replace(/\/+$/, '') + '/mcp/' + res.data.token;
				this.copied = false;
				this.name = '';
				await this.reload();
			} else {
				this.error = {
					code: 'create_failed',
					description: locale.errorCreate(res.error?.description ?? String(res.status))
				};
			}
		} catch (err) {
			console.error('Failed to create MCP token:', err);
			this.error = {
				code: 'exception',
				description: locale.errorCreate(err instanceof Error ? err.message : String(err))
			};
		} finally {
			this.creating = false;
		}
	};

	remove = async (id: string) => {
		if (this.deletingId) return;

		this.deletingId = id;
		this.error = null;

		try {
			const res = await deleteMcpToken(id);
			if (res.status >= 200 && res.status < 300) {
				await this.reload();
			} else {
				this.error = {
					code: 'delete_failed',
					description: locale.errorDelete(res.error?.description ?? String(res.status))
				};
			}
		} catch (err) {
			console.error('Failed to delete MCP token:', err);
			this.error = {
				code: 'exception',
				description: locale.errorDelete(err instanceof Error ? err.message : String(err))
			};
		} finally {
			this.deletingId = null;
		}
	};

	copy = async () => {
		if (!this.createdUrl) return;

		try {
			await navigator.clipboard.writeText(this.createdUrl);
			this.copied = true;
		} catch {
			this.copied = false;
		}
	};

	dismissCreated = () => {
		this.createdUrl = null;
		this.copied = false;
	};
}
