import type { Component } from 'svelte';
import ChartIcon from '$lib/icons/ChartIcon.svelte';
import DatabaseIcon from '$lib/icons/DatabaseIcon.svelte';
import GearIcon from '$lib/icons/GearIcon.svelte';
import McpIcon from '$lib/icons/McpIcon.svelte';
import AddAlertIcon from '$lib/icons/AddAlertIcon.svelte';
import MergeIcon from '$lib/icons/MergeIcon.svelte';
import QuestionIcon from '$lib/icons/QuestionIcon.svelte';
import SpeciesIcon from '$lib/icons/SpeciesIcon.svelte';
import StreetIcon from '$lib/icons/StreetIcon.svelte';
import StreetViewIcon from '$lib/icons/StreetViewIcon.svelte';
import TriangleIcon from '$lib/icons/TriangleIcon.svelte';
import UsersIcon from '$lib/icons/UsersIcon.svelte';
import { locale } from './tools.lang';

export type ToolGroup = 'fieldData' | 'insightsLibrary' | 'system';

export type Tool = {
	name: string;
	group: ToolGroup;
	description: string;
	href: string;
	icon: Component;
	permission?: string;
};

export const tools: Tool[] = [
	{
		name: locale.alerts(),
		group: 'insightsLibrary',
		description: locale.alertsDescription(),
		href: '/tools/alerts',
		icon: AddAlertIcon,
		permission: 'alert:manage'
	},
	{
		name: locale.trilaterate(),
		group: 'fieldData',
		description: locale.trilaterateDescription(),
		href: '/tools/range',
		icon: TriangleIcon,
		permission: 'tree:create'
	},
	{
		name: locale.duplicates(),
		group: 'fieldData',
		description: locale.duplicatesDescription(),
		href: '/tools/merge',
		icon: MergeIcon,
		permission: 'tree:delete'
	},
	{
		name: locale.guessSpecies(),
		group: 'fieldData',
		description: locale.guessSpeciesDescription(),
		href: '/tools/unknown-species',
		icon: QuestionIcon,
		permission: 'tree:create'
	},
	{
		name: locale.statistics(),
		group: 'insightsLibrary',
		description: locale.statisticsDescription(),
		href: '/tools/stats',
		icon: ChartIcon
	},
	{
		name: locale.reports(),
		group: 'insightsLibrary',
		description: locale.reportsDescription(),
		href: '/tools/street-report',
		icon: StreetIcon
	},
	{
		name: locale.panoramas(),
		group: 'fieldData',
		description: locale.panoramasDescription(),
		href: '/tools/panoramas',
		icon: StreetViewIcon,
		permission: 'pano:edit'
	},
	{
		name: locale.users(),
		group: 'system',
		description: locale.usersDescription(),
		href: '/tools/users',
		icon: UsersIcon,
		permission: 'user:manage'
	},
	{
		name: locale.species(),
		group: 'insightsLibrary',
		description: locale.speciesDescription(),
		href: '/tools/species',
		icon: SpeciesIcon,
		permission: 'species:manage'
	},
	{
		name: locale.exportData(),
		group: 'insightsLibrary',
		description: locale.exportDataDescription(),
		href: '/tools/export',
		icon: DatabaseIcon
	},
	{
		name: locale.mcp(),
		group: 'system',
		description: locale.mcpDescription(),
		href: '/tools/mcp-server',
		icon: McpIcon
	},
	{
		name: locale.configure(),
		group: 'system',
		description: locale.configureDescription(),
		href: '/tools/configure',
		icon: GearIcon,
		permission: 'instance:manage'
	}
];

export const isActiveTool = (href: string, pathname: string): boolean =>
	pathname === href || pathname.startsWith(`${href}/`);

export const toolGroupOrder: ToolGroup[] = ['fieldData', 'insightsLibrary', 'system'];
