import * as Sentry from '@sentry/sveltekit';

/**
 * Tags events and attributes logs with the tenant domain so they can be
 * queried separately, e.g. `domain:yerevan.treemaps.app`.
 */
export const setSentryDomain = (domain: string) => {
	Sentry.setTag('domain', domain);
	Sentry.setAttribute('domain', domain);
};
