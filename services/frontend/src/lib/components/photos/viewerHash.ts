import { pushState, replaceState } from '$app/navigation';

const HASH_PREFIX = '#photo=';

export function parsePhotoHash(hash: string): string | null {
	if (!hash.startsWith(HASH_PREFIX)) return null;
	const raw = hash.slice(HASH_PREFIX.length);
	if (!raw) return null;
	try {
		const decoded = decodeURIComponent(raw);
		return decoded || null;
	} catch {
		return null;
	}
}

export function formatPhotoHash(id: string): string {
	return `${HASH_PREFIX}${encodeURIComponent(id)}`;
}

export class ViewerHashController {
	private hasPushedHistory = false;

	open = (id: string) => {
		if (typeof window === 'undefined') return;
		pushState(formatPhotoHash(id), {});
		this.hasPushedHistory = true;
	};

	select = (id: string) => {
		if (typeof window === 'undefined') return;
		replaceState(formatPhotoHash(id), {});
	};

	close = () => {
		if (typeof window === 'undefined') return;
		if (this.hasPushedHistory) {
			this.hasPushedHistory = false;
			window.history.back();
			return;
		}
		replaceState(window.location.pathname + window.location.search, {});
	};

	readId = (): string | null => {
		if (typeof window === 'undefined') return null;
		return parsePhotoHash(window.location.hash);
	};

	watch = (onHashId: (id: string | null) => void): (() => void) => {
		if (typeof window === 'undefined') return () => {};
		const handleChange = () => {
			const id = this.readId();
			if (!id) {
				this.hasPushedHistory = false;
			}
			onHashId(id);
		};
		window.addEventListener('popstate', handleChange);
		window.addEventListener('hashchange', handleChange);
		return () => {
			window.removeEventListener('popstate', handleChange);
			window.removeEventListener('hashchange', handleChange);
		};
	};
}
