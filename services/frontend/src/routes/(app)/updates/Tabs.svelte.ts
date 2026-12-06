import { page } from '$app/state';
import { locale } from '$lib/locale';
import { routes } from '$lib/routes';

export class TabsLogic {
	tabs = $derived.by(() => {
		const path = page.url.pathname;

		return [
			{
				id: 'trees',
				title: locale.tabTrees(),
				link: routes.treeUpdates(),
				active: path === routes.treeUpdates()
			},
			{
				id: 'issues',
				title: locale.updatesIssues(),
				link: routes.issues(),
				active: path === routes.issues()
			}
		];
	});
}
