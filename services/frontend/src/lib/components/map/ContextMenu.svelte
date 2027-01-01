<script lang="ts">
	import BaseContextMenu from '$lib/components/menu/BaseContextMenu.svelte';
	import type { IContextMenuItem } from '$lib/components/menu/BaseContextMenu.svelte.ts';
	import LocationIcon from '$lib/icons/LocationIcon.svelte';
	import AddAlertIcon from '$lib/icons/AddAlertIcon.svelte';
	import AddRowIcon from '$lib/icons/AddRowIcon.svelte';
	import AddTreeIcon from '$lib/icons/AddTreeIcon.svelte';
	import AddWaterIcon from '$lib/icons/AddWaterIcon.svelte';
	import DownloadDataIcon from '$lib/icons/DownloadDataIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { ContextMenuLogic } from './ContextMenu.svelte.ts';

	const componentState = new ContextMenuLogic();

	$effect(() => componentState.subscribe());

	const items = $derived<IContextMenuItem[]>([
		{
			icon: AddTreeIcon,
			label: locale.addTitle(),
			disabled: !authStore.hasPermission('tree:create'),
			onClick: () => componentState.handleNavigate(routes.addTree())
		},
		{
			icon: AddRowIcon,
			label: locale.addRowTitle(),
			disabled: !authStore.hasPermission('tree:create'),
			onClick: () => componentState.handleNavigate(routes.addRow())
		},
		{
			icon: AddWaterIcon,
			label: locale.waterAddTitle(),
			disabled: !authStore.hasPermission('water:manage'),
			onClick: () => componentState.handleNavigate(routes.addWater())
		},
		{
			icon: AddAlertIcon,
			label: locale.addAlertTitle(),
			disabled: !authStore.hasPermission('alert:create'),
			onClick: () => componentState.handleNavigate(routes.addAlert())
		},
		{
			icon: DownloadDataIcon,
			label: locale.downloadData(),
			separator: true,
			onClick: componentState.handleDownload
		},
		{
			icon: LocationIcon,
			label: locale.copyCoordinates(),
			onClick: componentState.handleCopyCoordinates
		}
	]);
</script>

<BaseContextMenu
	open={componentState.open}
	position={componentState.position}
	{items}
	onClose={componentState.handleClose}
/>
