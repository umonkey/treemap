import { page } from '$app/state';
import { locale } from '$lib/locale';
import { routes } from '$lib/routes';
import { authStore } from '$lib/stores/authStore.svelte';

export class TabsLogic {
	tabs = $derived.by(() => {
		const path = page.url.pathname;

		const tabs = [
			{
				id: 'trees',
				title: locale.tabTrees(),
				link: routes.treeUpdates(),
				active: path === routes.treeUpdates()
			}
		];

		if (authStore.hasPermission('photo:read')) {
			tabs.push({
				id: 'photos',
				title: locale.tabPhotos(),
				link: routes.photoUpdates(),
				active: path === routes.photoUpdates()
			});
		}

		tabs.push({
			id: 'issues',
			title: locale.updatesIssues(),
			link: routes.issues(),
			active: path === routes.issues()
		});

		return tabs;
	});
}
