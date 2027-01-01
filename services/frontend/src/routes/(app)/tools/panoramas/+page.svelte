<script lang="ts">
	import { untrack } from 'svelte';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { storage_cost } from '$lib/utils/files';
	import { formatDate, formatDistance } from '$lib/utils/strings';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { getStatusLabel, PageState } from './page.svelte';

	const pageState = new PageState();

	const canEdit = $derived(authStore.hasPermission('pano:edit'));

	const totalBytes = $derived(pageState.panoramas.reduce((acc, p) => acc + (p.file_size ?? 0), 0));

	const formatFileSizeGb = (bytes: number | null | undefined): string =>
		`${((bytes ?? 0) / (1024 * 1024 * 1024)).toFixed(1)} GB`;

	$effect(() => {
		const cleanup = pageState.setup();
		untrack(() => pageState.reload());
		return cleanup;
	});
</script>

<svelte:head>
	<title>Panoramas — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="panoramas-title">Panoramas</h2>
	<span class="panoramas-count">{pageState.filteredPanoramas.length}</span>
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={920}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<AuthWrapper permission="pano:edit">
		<div class="panoramas-modal">
			<div class="panoramas-toolbar">
				<input
					class="panoramas-search"
					type="search"
					placeholder="Filter by date, title, or status…"
					aria-label="Filter panoramas"
					autocomplete="off"
					bind:value={pageState.query}
				/>
				<a class="panoramas-add" href="/tools/panoramas/add">Add panorama</a>
			</div>

			<div class="panoramas-table-wrap">
				{#if pageState.isLoading}
					<div class="panoramas-state" aria-busy="true">Loading panoramas…</div>
				{:else if pageState.error}
					<div class="panoramas-state error" role="alert">
						Error loading panoramas: {pageState.error.description}
					</div>
				{:else if pageState.filteredPanoramas.length > 0}
					<table class="panoramas-table">
						<thead>
							<tr>
								<th class="data-col-date">Date</th>
								<th class="data-col-visible">Visible</th>
								<th>Title</th>
								<th class="data-col-num">Images</th>
								<th class="data-col-num">Length</th>
								<th class="data-col-num">Size</th>
								<th class="data-col-status">Status</th>
							</tr>
						</thead>
						<tbody>
							{#each pageState.filteredPanoramas as pano (pano.id)}
								{@const status = getStatusLabel(pano.status)}
								<tr class:is-disabled={pano.status !== 'SUCCESS'}>
									<td class="data-col-date">{formatDate(pano.created_at)}</td>
									<td class="data-col-visible">
										<input
											class="data-visible-check"
											type="checkbox"
											checked={pano.visible}
											disabled={pano.status !== 'SUCCESS' || !canEdit}
											aria-label={`Toggle visibility for ${pano.title}`}
											onchange={(e) => pageState.updateVisibility(pano.id, e.currentTarget.checked)}
										/>
									</td>
									<td class="data-col-title">
										<a href="/tools/panoramas/{pano.id}">{pano.title}</a>
									</td>
									<td class="data-col-num data-col-images">{pano.image_count.toLocaleString()}</td>
									<td class="data-col-num">{formatDistance(pano.distance)} m</td>
									<td class="data-col-num">{formatFileSizeGb(pano.file_size)}</td>
									<td class="data-col-status">
										<span
											class="pano-status"
											class:is-ready={status === 'ready'}
											class:is-failure={status === 'failure' || status === 'needs files'}
											class:is-processing={status !== 'ready' &&
												status !== 'failure' &&
												status !== 'needs files'}>{status}</span
										>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
					<div class="panoramas-summary">
						Total file size: {Math.round(totalBytes / (1024 * 1024 * 1024))} GB ≈ {storage_cost(
							totalBytes
						)}/mo
					</div>
				{:else}
					<div class="panoramas-empty">
						{pageState.query.trim() ? 'No matching panoramas.' : 'No panoramas found.'}
					</div>
				{/if}
			</div>
		</div>
	</AuthWrapper>
</MapPanel>

<style>
	.panoramas-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.panoramas-count {
		display: inline-flex;
		align-items: center;
		padding: 1px 7px;
		border-radius: var(--radius-full);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.panoramas-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.panoramas-toolbar {
		flex: 0 0 auto;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
	}

	.panoramas-search {
		flex: 1 1 auto;
		min-width: 0;
		height: 34px;
		padding: 0 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		outline: none;
	}

	.panoramas-search:focus {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.panoramas-search::placeholder {
		color: var(--text-muted);
	}

	.panoramas-add {
		flex: 0 0 auto;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 34px;
		padding: 0 12px;
		border-radius: var(--radius-control);
		background: var(--accent);
		color: var(--text-inverse);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.panoramas-add:hover {
		background: var(--accent-hover);
	}

	.panoramas-add:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.panoramas-table-wrap {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		overflow-x: auto;
	}

	.panoramas-table {
		width: 100%;
		min-width: 640px;
		border-collapse: collapse;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.panoramas-table thead th {
		position: sticky;
		top: 0;
		z-index: 1;
		background: var(--surface-solid);
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		text-align: left;
		padding: 9px 16px;
		border-bottom: 1px solid var(--border-strong);
		white-space: nowrap;
	}

	.panoramas-table thead th.data-col-visible {
		text-align: center;
	}

	.panoramas-table thead th.data-col-num {
		text-align: right;
	}

	.panoramas-table tbody td {
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		vertical-align: top;
		color: var(--text-primary);
	}

	.panoramas-table tbody tr:hover {
		background: var(--surface-hover);
	}

	.panoramas-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.panoramas-table tbody tr.is-disabled {
		opacity: 0.55;
	}

	.panoramas-table .data-col-date {
		width: 108px;
		white-space: nowrap;
		color: var(--text-secondary);
		font-variant-numeric: tabular-nums;
	}

	.panoramas-table .data-col-visible {
		width: 64px;
		text-align: center;
	}

	.data-visible-check {
		width: 15px;
		height: 15px;
		margin: 0;
		accent-color: var(--accent);
		cursor: pointer;
		vertical-align: middle;
	}

	.data-visible-check:disabled {
		cursor: not-allowed;
	}

	.panoramas-table .data-col-title {
		font-weight: 600;
	}

	.panoramas-table .data-col-title a {
		color: inherit;
		text-decoration: none;
	}

	.panoramas-table .data-col-title a:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.panoramas-table .data-col-num {
		width: 92px;
		text-align: right;
		white-space: nowrap;
		font-variant-numeric: tabular-nums;
		color: var(--text-secondary);
	}

	.panoramas-table .data-col-status {
		width: 96px;
		white-space: nowrap;
	}

	.pano-status {
		display: inline-flex;
		align-items: center;
		padding: 2px 8px;
		border-radius: var(--radius-full);
		font-size: 11px;
		font-weight: 700;
		text-transform: capitalize;
	}

	.pano-status.is-ready {
		background: var(--status-healthy-soft);
		color: var(--status-healthy);
	}

	.pano-status.is-failure {
		background: var(--status-hazard-soft);
		color: var(--status-hazard);
	}

	.pano-status.is-processing {
		background: var(--surface-muted);
		color: var(--text-secondary);
	}

	.panoramas-summary {
		padding: 10px 16px;
		border-top: 1px solid var(--border);
		color: var(--text-muted);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.panoramas-state,
	.panoramas-empty {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.panoramas-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.panoramas-toolbar {
			padding: 10px 14px;
		}

		.panoramas-table {
			min-width: 0;
			display: block;
		}

		.panoramas-table thead {
			display: none;
		}

		.panoramas-table tbody {
			display: block;
		}

		.panoramas-table tbody tr {
			display: flex;
			flex-wrap: wrap;
			align-items: center;
			gap: 4px 8px;
			padding: 11px 14px;
			border-bottom: 1px solid var(--border);
		}

		.panoramas-table tbody tr:last-child {
			border-bottom: 0;
		}

		.panoramas-table tbody tr::after {
			content: '';
			order: 4;
			flex-basis: 100%;
			height: 0;
		}

		.panoramas-table tbody td {
			padding: 0;
			border-bottom: 0;
			width: auto;
			text-align: left;
		}

		.panoramas-table .data-col-visible {
			order: 1;
			flex: 0 0 auto;
			width: 22px;
		}

		.panoramas-table .data-col-title {
			order: 2;
			flex: 1 1 0;
			min-width: 0;
			font-size: var(--text-sm);
			line-height: 1.3;
		}

		.panoramas-table .data-col-status {
			order: 3;
			flex: 0 0 auto;
		}

		.panoramas-table .data-col-date {
			order: 5;
			width: auto;
			margin-left: 30px;
			font-size: 11px;
			color: var(--text-muted);
		}

		.panoramas-table .data-col-num {
			order: 6;
			width: auto;
			font-size: 11px;
			color: var(--text-muted);
			white-space: nowrap;
		}

		.panoramas-table .data-col-num::before {
			content: '·';
			margin-right: 8px;
			opacity: 0.6;
		}

		.panoramas-table .data-col-images::after {
			content: ' imgs';
		}

		.panoramas-summary {
			padding: 10px 14px calc(10px + env(safe-area-inset-bottom));
		}
	}
</style>
