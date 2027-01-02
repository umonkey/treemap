import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ThemeStore } from './themeStore.svelte';

type ChangeListener = (event: MediaQueryListEvent) => void;

const createMatchMediaMock = (initialMatches: boolean) => {
	const listeners = new Set<ChangeListener>();
	const addEventListener = vi.fn((type: string, listener: ChangeListener) => {
		if (type === 'change') {
			listeners.add(listener);
		}
	});
	const removeEventListener = vi.fn((type: string, listener: ChangeListener) => {
		if (type === 'change') {
			listeners.delete(listener);
		}
	});
	const mediaQuery = {
		matches: initialMatches,
		media: '(prefers-color-scheme: dark)',
		onchange: null,
		addListener: vi.fn(),
		removeListener: vi.fn(),
		addEventListener,
		removeEventListener,
		dispatchEvent: vi.fn()
	};
	const matchMedia = vi.fn().mockReturnValue(mediaQuery);

	return {
		mediaQuery,
		matchMedia,
		addEventListener,
		removeEventListener,
		emit: (matches: boolean) => {
			mediaQuery.matches = matches;

			for (const listener of [...listeners]) {
				listener({ matches } as MediaQueryListEvent);
			}
		},
		listenerCount: () => listeners.size
	};
};

const stubMatchMedia = (mock: ReturnType<typeof createMatchMediaMock>) => {
	window.matchMedia = mock.matchMedia as unknown as typeof window.matchMedia;
};

describe('ThemeStore', () => {
	let originalMatchMedia: typeof window.matchMedia;

	beforeEach(() => {
		originalMatchMedia = window.matchMedia;
	});

	afterEach(() => {
		window.matchMedia = originalMatchMedia;
		vi.restoreAllMocks();
	});

	it('reads a dark preference on construction', () => {
		const mock = createMatchMediaMock(true);
		stubMatchMedia(mock);

		const store = new ThemeStore();

		expect(mock.matchMedia).toHaveBeenCalledWith('(prefers-color-scheme: dark)');
		expect(store.isDark).toBe(true);
	});

	it('reads a light preference on construction', () => {
		const mock = createMatchMediaMock(false);
		stubMatchMedia(mock);

		const store = new ThemeStore();

		expect(store.isDark).toBe(false);
	});

	it('init attaches a change listener and refreshes the state', () => {
		const mock = createMatchMediaMock(false);
		stubMatchMedia(mock);
		const store = new ThemeStore();

		mock.mediaQuery.matches = true;
		store.init();

		expect(store.isDark).toBe(true);
		expect(mock.addEventListener).toHaveBeenCalledWith('change', expect.any(Function));
		expect(mock.listenerCount()).toBe(1);
	});

	it('init is idempotent', () => {
		const mock = createMatchMediaMock(false);
		stubMatchMedia(mock);
		const store = new ThemeStore();

		store.init();
		store.init();

		expect(mock.addEventListener).toHaveBeenCalledTimes(1);
		expect(mock.listenerCount()).toBe(1);
	});

	it('updates isDark when the media query changes', () => {
		const mock = createMatchMediaMock(false);
		stubMatchMedia(mock);
		const store = new ThemeStore();
		store.init();

		mock.emit(true);
		expect(store.isDark).toBe(true);

		mock.emit(false);
		expect(store.isDark).toBe(false);
	});

	it('destroy removes the change listener', () => {
		const mock = createMatchMediaMock(false);
		stubMatchMedia(mock);
		const store = new ThemeStore();
		store.init();
		const listener = mock.addEventListener.mock.calls[0][1];

		store.destroy();

		expect(mock.removeEventListener).toHaveBeenCalledWith('change', listener);
		expect(mock.listenerCount()).toBe(0);

		mock.emit(true);
		expect(store.isDark).toBe(false);
	});

	it('handles a missing matchMedia safely', () => {
		window.matchMedia = undefined as unknown as typeof window.matchMedia;

		const store = new ThemeStore();

		expect(store.isDark).toBe(false);
		expect(() => store.init()).not.toThrow();
		expect(() => store.destroy()).not.toThrow();
	});
});
