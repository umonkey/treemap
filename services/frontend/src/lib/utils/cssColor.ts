import { themeStore } from '$lib/stores/themeStore.svelte';

export const resolveCssColor = (token: string): string => {
	if (typeof document === 'undefined' || typeof getComputedStyle !== 'function') {
		return '';
	}

	const parent = document.body ?? document.documentElement;

	if (!parent) {
		return '';
	}

	const probe = document.createElement('div');
	probe.style.position = 'absolute';
	probe.style.visibility = 'hidden';
	probe.style.pointerEvents = 'none';
	probe.style.colorScheme = themeStore.isDark ? 'dark' : 'light';
	probe.style.color = `var(${token})`;
	parent.appendChild(probe);

	const color = getComputedStyle(probe).color;
	probe.remove();

	return color;
};
