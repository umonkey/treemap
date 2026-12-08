<script lang="ts">
	import type { IAlert } from '$lib/api/alerts';
	import CopyableText from '$lib/components/CopyableText.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { formatDateTime } from '$lib/utils/strings';
	import { locale } from '../lang';

	const { alert }: { alert: IAlert } = $props();

	const coords = $derived(
		alert.lat !== null && alert.lon !== null
			? `${alert.lat.toFixed(6)}, ${alert.lon.toFixed(6)}`
			: undefined
	);
</script>

<table class="alert-sheet">
	<tbody>
		<tr>
			<th>{locale.whenAddedLabel()}</th>
			<td>{formatDateTime(alert.created_at)}</td>
		</tr>
		{#if coords}
			<tr>
				<th>{appLocale.locationLabel()}</th>
				<td>
					<CopyableText value={coords} title={appLocale.copyCoordinates()} />
				</td>
			</tr>
		{/if}
		<tr>
			<th>{appLocale.objectIdLabel()}</th>
			<td>
				<CopyableText value={alert.id} title={appLocale.copyId()} />
			</td>
		</tr>
	</tbody>
</table>

<style>
	.alert-sheet {
		width: 100%;
		border-collapse: separate;
		border-spacing: 0;
		border: 1px solid var(--color-sep);
		border-radius: var(--radius-md);
		overflow: hidden;
		font-size: var(--text-sm);
	}

	tr:not(:last-child) th,
	tr:not(:last-child) td {
		border-bottom: 1px solid var(--color-sep);
	}

	th {
		padding: var(--space-sm) var(--space-md);
		text-align: left;
		font-weight: 500;
		color: var(--color-text-muted);
		white-space: nowrap;
		vertical-align: top;
	}

	td {
		padding: var(--space-sm) var(--space-md);
		text-align: right;
		color: var(--color-text);
		vertical-align: top;
	}
</style>
