import CameraIcon from '$lib/icons/CameraIcon.svelte';
import ClockIcon from '$lib/icons/ClockIcon.svelte';
import ExclamationTriangleIcon from '$lib/icons/ExclamationTriangleIcon.svelte';
import HelpIcon from '$lib/icons/HelpIcon.svelte';
import { locale } from '$lib/locale';
import { routes } from '$lib/routes';
import type { Component } from 'svelte';

export interface IWaterTab {
	id: string;
	title: string;
	url: string;
	icon: Component;
	/** Relative path appended to a water URL to stay on this tab. */
	suffix: string;
}

export const waterTabs = (id: string, canReadPhotos = true): IWaterTab[] => [
	{
		id: 'preview',
		title: locale.treeTabsInfo(),
		url: routes.waterDetails(id),
		icon: HelpIcon,
		suffix: ''
	},
	...(canReadPhotos
		? [
				{
					id: 'photos',
					title: locale.treeTabsPhotos(),
					url: routes.waterPhotos(id),
					icon: CameraIcon,
					suffix: '/photos'
				}
			]
		: []),
	{
		id: 'comments',
		title: locale.treeTabsIssues(),
		url: routes.waterComments(id),
		icon: ExclamationTriangleIcon,
		suffix: '/comments'
	},
	{
		id: 'history',
		title: locale.treeTabsLog(),
		url: routes.waterHistory(id),
		icon: ClockIcon,
		suffix: '/history'
	}
];

/** The tab the current URL belongs to, or undefined for a non-tab sub-page. */
export const activeWaterTab = (
	pathname: string,
	id: string,
	canReadPhotos = true
): IWaterTab | undefined => waterTabs(id, canReadPhotos).find((tab) => tab.url === pathname);
