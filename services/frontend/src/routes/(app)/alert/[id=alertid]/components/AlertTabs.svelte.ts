import CameraIcon from '$lib/icons/CameraIcon.svelte';
import ChatIcon from '$lib/icons/ChatIcon.svelte';
import ClockIcon from '$lib/icons/ClockIcon.svelte';
import HelpIcon from '$lib/icons/HelpIcon.svelte';
import { locale } from '$lib/locale';
import { routes } from '$lib/routes';
import type { Component } from 'svelte';

export interface IAlertTab {
	id: string;
	title: string;
	url: string;
	icon: Component;
	/** Relative path appended to an alert URL to stay on this tab. */
	suffix: string;
}

export const alertTabs = (id: string, canReadPhotos = true): IAlertTab[] => [
	{
		id: 'info',
		title: locale.treeTabsInfo(),
		url: routes.alertDetails(id),
		icon: HelpIcon,
		suffix: ''
	},
	...(canReadPhotos
		? [
				{
					id: 'photos',
					title: locale.treeTabsPhotos(),
					url: routes.alertPhotos(id),
					icon: CameraIcon,
					suffix: '/photos'
				}
			]
		: []),
	{
		id: 'comments',
		title: locale.treeTabsComments(),
		url: routes.alertComments(id),
		icon: ChatIcon,
		suffix: '/comments'
	},
	{
		id: 'history',
		title: locale.treeTabsLog(),
		url: routes.alertHistory(id),
		icon: ClockIcon,
		suffix: '/history'
	}
];

/** The tab the current URL belongs to, or undefined for a non-tab sub-page. */
export const activeAlertTab = (
	pathname: string,
	id: string,
	canReadPhotos = true
): IAlertTab | undefined => alertTabs(id, canReadPhotos).find((tab) => tab.url === pathname);
