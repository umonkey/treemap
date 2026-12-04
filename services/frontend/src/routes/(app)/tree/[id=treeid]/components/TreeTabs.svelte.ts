import CameraIcon from '$lib/icons/CameraIcon.svelte';
import CheckBoxIcon from '$lib/icons/CheckBoxIcon.svelte';
import ClockIcon from '$lib/icons/ClockIcon.svelte';
import ExclamationTriangleIcon from '$lib/icons/ExclamationTriangleIcon.svelte';
import HelpIcon from '$lib/icons/HelpIcon.svelte';
import { locale } from '$lib/locale';
import { routes } from '$lib/routes';
import type { Component } from 'svelte';

export interface ITreeTab {
	id: string;
	title: string;
	url: string;
	icon: Component;
	/** Relative path appended to a tree URL to stay on this tab. */
	suffix: string;
}

export const treeTabs = (id: string, canReadPhotos = true): ITreeTab[] => [
	{
		id: 'preview',
		title: locale.treeTabsInfo(),
		url: routes.treeDetails(id),
		icon: HelpIcon,
		suffix: ''
	},
	...(canReadPhotos
		? [
				{
					id: 'photos',
					title: locale.treeTabsPhotos(),
					url: routes.treePhotos(id),
					icon: CameraIcon,
					suffix: '/photos'
				}
			]
		: []),
	{
		id: 'observations',
		title: locale.treeTabsChecks(),
		url: routes.treeObservations(id),
		icon: CheckBoxIcon,
		suffix: '/observations'
	},
	{
		id: 'comments',
		title: locale.treeTabsIssues(),
		url: routes.treeComments(id),
		icon: ExclamationTriangleIcon,
		suffix: '/comments'
	},
	{
		id: 'history',
		title: locale.treeTabsLog(),
		url: routes.treeHistory(id),
		icon: ClockIcon,
		suffix: '/history'
	}
];

/** The tab the current URL belongs to, or undefined for a non-tab sub-page. */
export const activeTreeTab = (
	pathname: string,
	id: string,
	canReadPhotos = true
): ITreeTab | undefined => treeTabs(id, canReadPhotos).find((tab) => tab.url === pathname);
