import CameraIcon from '$lib/icons/CameraIcon.svelte';
import ClockIcon from '$lib/icons/ClockIcon.svelte';
import ExclamationTriangleIcon from '$lib/icons/ExclamationTriangleIcon.svelte';
import HelpIcon from '$lib/icons/HelpIcon.svelte';
import { locale } from '$lib/locale';
import { routes } from '$lib/routes';
import type { Component } from 'svelte';

export interface IUserTab {
	id: string;
	title: string;
	url: string;
	icon: Component;
}

export const userTabs = (id: string, canReadPhotos = true): IUserTab[] => [
	{
		id: 'preview',
		title: locale.treeTabsInfo(),
		url: routes.userDetails(id),
		icon: HelpIcon
	},
	...(canReadPhotos
		? [
				{
					id: 'photos',
					title: locale.treeTabsPhotos(),
					url: routes.userPhotos(id),
					icon: CameraIcon
				}
			]
		: []),
	{
		id: 'comments',
		title: locale.treeTabsIssues(),
		url: routes.userComments(id),
		icon: ExclamationTriangleIcon
	},
	{
		id: 'history',
		title: locale.treeTabsLog(),
		url: routes.userHistory(id),
		icon: ClockIcon
	}
];

/** The tab the current URL belongs to, or undefined if none matches. */
export const activeUserTab = (
	pathname: string,
	id: string,
	canReadPhotos = true
): IUserTab | undefined => userTabs(id, canReadPhotos).find((tab) => tab.url === pathname);
