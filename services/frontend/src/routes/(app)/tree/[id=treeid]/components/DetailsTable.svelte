<script lang="ts">
	import { showInfo } from '$lib/errors';
	import { locale } from '$lib/locale';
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
	const notes = $derived(tree.notes?.trim() ?? '');

	const copyText = async (text: string) => {
		if (!text) return;

		try {
			await navigator.clipboard.writeText(text);
			showInfo(locale.copiedToClipboard());
		} catch (e) {
			console.error('Failed to copy to clipboard', e);
		}
	};
</script>

{#if hasYear || hasStatus || hasLocation || hasId || notes}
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
					<td class="coords">
						<button
							type="button"
							class="copy-btn"
							onclick={() => copyText(coordsText)}
							title={locale.copyCoordinates()}
						>
							{coordsText}
						</button>
					</td>
				</tr>
			{/if}
			{#if hasId}
				<tr>
					<th>{locale.objectIdLabel()}</th>
					<td>
						<button
							type="button"
							class="copy-btn"
							onclick={() => copyText(tree.id)}
							title={locale.copyId()}
						>
							{tree.id}
						</button>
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
		border: 1px solid var(--sep-color);
		border-radius: 0.5rem;
		overflow: hidden;
		font-size: 0.875rem;
	}

	tr:not(:last-child) th,
	tr:not(:last-child) td {
		border-bottom: 1px solid var(--sep-color);
	}

	th {
		padding: 8px 12px;
		text-align: left;
		font-weight: 500;
		color: var(--text-color-inactive);
		white-space: nowrap;
		vertical-align: top;
	}

	td {
		padding: 8px 12px;
		text-align: right;
		color: var(--text-color);
		vertical-align: top;
	}

	.coords {
		font-variant-numeric: tabular-nums;
	}

	.notes {
		white-space: pre-wrap;
		word-break: break-word;
	}

	.copy-btn {
		background: none;
		border: none;
		padding: 0;
		margin: 0;
		font: inherit;
		color: inherit;
		text-align: right;
		cursor: pointer;
		word-break: break-all;

		&:hover {
			text-decoration: underline;
		}
	}
</style>
