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

{#if hasYear || hasStatus || hasLocation || hasId || hasAddedBy || hasReplaces || hasReplacedBy || notes}
	<table class="details-table">
		<tbody>
			{#if hasYear}
				<tr>
					<th>{locale.yearLabel()}</th>
					<td>{tree.year}</td>
				</tr>
			{/if}
			{#if hasStatus}
				<tr>
					<th>{locale.statusLabel()}</th>
					<td>{formatState(tree.state)}</td>
				</tr>
			{/if}
			{#if hasLocation}
				<tr>
					<th>{locale.locationLabel()}</th>
					<td>
						<CopyableText value={coordsText} title={locale.copyCoordinates()} />
					</td>
				</tr>
			{/if}
			{#if hasId}
				<tr>
					<th>{locale.objectIdLabel()}</th>
					<td>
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
{/if}

<style>
	.details-table {
		width: 100%;
		border-collapse: separate;
		border-spacing: 0;
		border: 1px solid var(--color-sep);
		border-radius: var(--radius-md);
		background-color: light-dark(#fff, transparent);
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

	.notes {
		white-space: pre-wrap;
		word-break: break-word;
	}
</style>
