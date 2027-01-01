<script lang="ts">
	import CopyableText from '$lib/components/CopyableText.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { userStore } from '$lib/stores/userStore.svelte';
	import type { IWaterSource } from '$lib/types';

	const { source }: { source: IWaterSource } = $props();

	const user = $derived(source.created_by ? userStore.get(source.created_by) : undefined);
	const coords = $derived(`${source.lat.toFixed(6)}, ${source.lon.toFixed(6)}`);
</script>

<table class="details-table">
	<tbody>
		<tr>
			<th>{locale.statusLabel()}</th>
			<td>
				<span class="badge" data-state={source.status}>{locale.waterStatus(source.status)}</span>
			</td>
		</tr>
		<tr>
			<th>{locale.locationLabel()}</th>
			<td class="mono">
				<CopyableText value={coords} title={locale.copyCoordinates()} />
			</td>
		</tr>
		<tr>
			<th>{locale.objectIdLabel()}</th>
			<td class="mono">
				<CopyableText value={source.id} title={locale.copyId()} />
			</td>
		</tr>
		<tr>
			<th>{locale.addedByLabel()}</th>
			<td>
				{#if user}
					<a href={routes.userDetails(source.created_by)}>{user.name}</a>
				{:else}
					{locale.userUnknown()}
				{/if}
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

	td a {
		color: var(--text-primary);
		font-weight: 500;
	}

	.badge {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: var(--text-xs);
		font-weight: 600;
		padding: 2px 9px;
		border-radius: var(--radius-full);
		color: var(--text-muted);
		background: var(--surface-muted);

		&::before {
			content: '';
			width: 6px;
			height: 6px;
			border-radius: 50%;
			background: currentColor;
		}

		&[data-state='operational'] {
			color: var(--status-healthy);
			background: var(--status-healthy-soft);
		}

		&[data-state='dead'] {
			color: var(--status-hazard);
			background: var(--status-hazard-soft);
		}

		&[data-state='gone'] {
			color: var(--text-muted);
			background: var(--surface-muted);
		}
	}
</style>
