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

<table class="water-sheet">
	<tbody>
		<tr>
			<th>{locale.statusLabel()}</th>
			<td>{locale.waterStatus(source.status)}</td>
		</tr>
		<tr>
			<th>{locale.locationLabel()}</th>
			<td>
				<CopyableText value={coords} title={locale.copyCoordinates()} />
			</td>
		</tr>
		<tr>
			<th>{locale.objectIdLabel()}</th>
			<td>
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
	.water-sheet {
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
