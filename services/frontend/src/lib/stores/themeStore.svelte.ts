const DARK_QUERY = '(prefers-color-scheme: dark)';

const getMediaQuery = (): MediaQueryList | null => {
	if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
		return null;
	}

	return window.matchMedia(DARK_QUERY);
};

export class ThemeStore {
	isDark = $state(false);
	private mediaQuery: MediaQueryList | null = null;
	private handleChange = (event: MediaQueryListEvent) => {
		this.isDark = event.matches;
	};

	public constructor() {
		const mediaQuery = getMediaQuery();

		if (mediaQuery) {
			this.isDark = mediaQuery.matches;
		}
	}

	public init = () => {
		if (this.mediaQuery) {
			return;
		}

		const mediaQuery = getMediaQuery();

		if (!mediaQuery) {
			return;
		}

		this.mediaQuery = mediaQuery;
		this.isDark = mediaQuery.matches;
		mediaQuery.addEventListener('change', this.handleChange);
	};

	public destroy = () => {
		if (!this.mediaQuery) {
			return;
		}

		this.mediaQuery.removeEventListener('change', this.handleChange);
		this.mediaQuery = null;
	};
}

export const themeStore = new ThemeStore();
