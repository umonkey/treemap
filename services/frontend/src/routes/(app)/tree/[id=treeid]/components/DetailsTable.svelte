<script lang="ts">
	import CopyableText from '$lib/components/CopyableText.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { userStore } from '$lib/stores/userStore.svelte';
	import type { ITree } from '$lib/types';
	import { formatState } from '$lib/utils/trees';

	const { tree } = $props<{
		tree: ITree;
	}>();

	const hasYear = $derived(tree.year !== null && tree.year !== undefined && tree.year > 0);
	const hasStatus = $derived(Boolean(tree.state));
	const hasLocation = $derived(Number.isFinite(tree.lat) && Number.isFinite(tree.lon));
	const coordsText = $derived(hasLocation ? `${tree.lat.toFixed(6)}, ${tree.lon.toFixed(6)}` : '');
	const hasId = $derived(Boolean(tree.id));
	const addedByUser = $derived(tree.added_by ? userStore.get(tree.added_by) : undefined);
	const hasAddedBy = $derived(Boolean(tree.added_by));
	const hasReplaces = $derived(Boolean(tree.replaces));
	const hasReplacedBy = $derived(Boolean(tree.replaced_by));
	const notes = $derived(tree.notes?.trim() ?? '');
</script>

<table class="details-table">
	<tbody>
		{#if hasStatus}
			<tr>
				<th>{locale.statusLabel()}</th>
				<td><span class="badge" data-state={tree.state}>{formatState(tree.state)}</span></td>
			</tr>
		{/if}
		<tr>
			<th>{locale.addressLabel()}</th>
			<td>{tree.address ?? locale.addressUnknown()}</td>
		</tr>
		{#if hasYear}
			<tr>
				<th>{locale.yearLabel()}</th>
				<td>{tree.year}</td>
			</tr>
		{/if}
		{#if hasLocation}
			<tr>
				<th>{locale.locationLabel()}</th>
				<td class="mono">
					<CopyableText value={coordsText} title={locale.copyCoordinates()} />
				</td>
			</tr>
		{/if}
		{#if hasId}
			<tr>
				<th>{locale.objectIdLabel()}</th>
				<td class="mono">
					<CopyableText value={tree.id} title={locale.copyId()} />
				</td>
			</tr>
		{/if}
		{#if hasAddedBy}
			<tr>
				<th>{locale.addedByLabel()}</th>
				<td>
					<a href={routes.userDetails(tree.added_by)}>
						{addedByUser ? addedByUser.name : locale.userUnknown()}
					</a>
				</td>
			</tr>
		{/if}
		{#if hasReplaces && tree.replaces}
			<tr>
				<th>{locale.replacesTreeLabel()}</th>
				<td>
					<a href={routes.treeDetails(tree.replaces)}>{tree.replaces}</a>
				</td>
			</tr>
		{/if}
		{#if hasReplacedBy && tree.replaced_by}
			<tr>
				<th>{locale.replacedByTreeLabel()}</th>
				<td>
					<a href={routes.treeDetails(tree.replaced_by)}>{tree.replaced_by}</a>
				</td>
			</tr>
		{/if}
		{#if notes}
			<tr>
				<th>{locale.notesLabel()}</th>
				<td class="notes">{notes}</td>
			</tr>
		{/if}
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

	.notes {
		white-space: pre-wrap;
		word-break: break-word;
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

		&[data-state='alive'],
		&[data-state='healthy'] {
			color: var(--status-healthy);
			background: var(--status-healthy-soft);
		}

		&[data-state='dead'] {
			color: var(--status-hazard);
			background: var(--status-hazard-soft);
		}

		&[data-state='replaced'] {
			color: var(--status-heritage);
			background: var(--status-heritage-soft);
		}

		&[data-state='stump'] {
			color: var(--status-watch);
			background: var(--status-watch-soft);
		}

		&[data-state='gone'] {
			color: var(--text-muted);
			background: var(--surface-muted);
		}
	}
</style>
