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

<table class="details-table">
	<tbody>
		<tr>
			<th>{locale.whenAddedLabel()}</th>
			<td>{formatDateTime(alert.created_at)}</td>
		</tr>
		{#if coords}
			<tr>
				<th>{appLocale.locationLabel()}</th>
				<td class="mono">
					<CopyableText value={coords} title={appLocale.copyCoordinates()} />
				</td>
			</tr>
		{/if}
		<tr>
			<th>{appLocale.objectIdLabel()}</th>
			<td class="mono">
				<CopyableText value={alert.id} title={appLocale.copyId()} />
			</td>
		</tr>
	</tbody>
</table>

<style>
	.details-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-xs);
	}

	tr + tr th,
	tr + tr td {
		border-top: 1px solid var(--border);
	}

	th {
		width: 38%;
		padding: 7px 6px 7px 0;
		text-align: left;
		font-weight: 500;
		color: var(--text-muted);
		white-space: nowrap;
		vertical-align: top;
	}

	td {
		padding: 7px 0;
		text-align: right;
		color: var(--text-primary);
		font-weight: 500;
		vertical-align: top;
	}

	td.mono {
		font-family: var(--font-mono);
		font-size: 11px;
	}
</style>
