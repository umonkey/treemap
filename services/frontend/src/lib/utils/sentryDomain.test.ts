import { describe, expect, it, vi } from 'vitest';

const { mockedSetTag, mockedSetAttribute } = vi.hoisted(() => ({
	mockedSetTag: vi.fn(),
	mockedSetAttribute: vi.fn()
}));

vi.mock('@sentry/sveltekit', () => ({
	setTag: mockedSetTag,
	setAttribute: mockedSetAttribute
}));

import { setSentryDomain } from './sentryDomain';

describe('sentryDomain', () => {
	it('tags events with the domain', () => {
		setSentryDomain('yerevan.treemaps.app');

		expect(mockedSetTag).toHaveBeenCalledWith('domain', 'yerevan.treemaps.app');
	});

	it('attributes logs with the domain', () => {
		setSentryDomain('barreiro.treemaps.app');

		expect(mockedSetAttribute).toHaveBeenCalledWith('domain', 'barreiro.treemaps.app');
	});
});
