<script lang="ts">
	import { untrack } from 'svelte';
	import CloseOnEscape from '$lib/components/layout/CloseOnEscape.svelte';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import DownloadDataIcon from '$lib/icons/DownloadDataIcon.svelte';
	import { mapPoiStore } from '$lib/stores/mapPoi.svelte';
	import type { IBounds } from '$lib/types';
	import { formatSize } from '$lib/utils/strings';
	import { locale } from './DownloadDataDialog.lang';
	import { countVisibleTrees, DownloadDataDialogLogic } from './DownloadDataDialog.svelte.ts';

	const { bounds, onClose }: { bounds?: IBounds | undefined; onClose: () => void } = $props();

	const pageState = new DownloadDataDialogLogic();
	const visibleCount = $derived(countVisibleTrees(bounds, mapPoiStore.trees));

	// The tools popover lives inside the map container, whose stacking context
	// would keep the modal below other map chrome. Moving the dialog to <body>
	// lets it cover the whole viewport like the route-based modals.
	const portal = (node: HTMLElement) => {
		document.body.appendChild(node);
		return {
			destroy() {
				node.remove();
			}
		};
	};

	$effect(() => {
		untrack(() => pageState.reload());
	});
</script>

{#snippet header()}
	<h2 class="download-title">{locale.title()}</h2>
{/snippet}

<div use:portal>
	<CloseOnEscape {onClose} />
	<MapPanel
		{onClose}
		modal
		modalWidth={620}
		modalHeight={680}
		dividedHeader
		nopadding
		noScroll
		{header}
	>
		<div class="download-body">
			<section class="download-section" aria-label={locale.currentViewport()}>
				<div class="download-section-title">{locale.currentViewport()}</div>
				<div class="download-viewport-card">
					<div class="download-viewport-info">
						<div class="download-viewport-title">{locale.viewportTitle()}</div>
						<div class="download-viewport-meta" aria-live="polite">
							{locale.treesInView(visibleCount)}
						</div>
					</div>
					<button
						type="button"
						class="download-btn-primary"
						disabled={pageState.exporting}
						onclick={() => pageState.exportGeoJSON(bounds)}
					>
						<DownloadDataIcon />
						<span>{locale.downloadGeoJson()}</span>
					</button>
				</div>
			</section>

			<section class="download-section" aria-label={locale.recentDumps()}>
				<div class="download-section-title">{locale.recentDumps()}</div>
				{#if pageState.loading}
					<div class="download-table-state" aria-busy="true">{locale.loading()}</div>
				{:else if pageState.error}
					<div class="download-table-state error" role="alert">
						{locale.error(pageState.error.description)}
					</div>
				{:else if pageState.files.length === 0}
					<div class="download-table-state">{locale.noExports()}</div>
				{:else}
					<div class="download-table-wrap">
						<table class="download-table">
							<thead>
								<tr>
									<th>{locale.file()}</th>
									<th class="col-size">{locale.size()}</th>
									<th class="col-action" aria-label={locale.download()}></th>
								</tr>
							</thead>
							<tbody>
								{#each pageState.files as file (file.name)}
									<tr>
										<td>
											<span class="dump-filename">{file.name}</span>
										</td>
										<td class="col-size">{formatSize(file.size)}</td>
										<td class="col-action">
											<a
												class="dump-dl-btn"
												href={file.url}
												download
												aria-label={locale.downloadFile(file.name)}
											>
												<DownloadDataIcon />
												<span>{locale.download()}</span>
											</a>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		</div>
	</MapPanel>
</div>

<style>
	.download-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.download-body {
		padding: 16px;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 20px;
		flex: 1 1 auto;
		min-height: 0;
	}

	.download-section {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.download-section-title {
		font-size: var(--text-xs);
		font-weight: 700;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--text-muted);
	}

	.download-viewport-card {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 14px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-muted);
	}

	.download-viewport-info {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.download-viewport-title {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
	}

	.download-viewport-meta {
		font-size: var(--text-xs);
		color: var(--text-secondary);
		font-variant-numeric: tabular-nums;
	}

	.download-btn-primary {
		height: 36px;
		padding: 0 14px;
		border-radius: var(--radius-control);
		border: none;
		background: var(--accent);
		color: var(--text-inverse);
		font: inherit;
		font-size: var(--text-sm);
		font-weight: 600;
		cursor: pointer;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		white-space: nowrap;
		flex-shrink: 0;
		transition: background 0.14s var(--ease-standard);
	}

	.download-btn-primary :global(svg) {
		width: 15px;
		height: 15px;
	}

	.download-btn-primary:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.download-btn-primary:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.download-btn-primary:disabled {
		opacity: 0.6;
		cursor: default;
	}

	.download-table-wrap {
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		overflow: hidden;
	}

	.download-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-xs);
	}

	.download-table th {
		text-align: left;
		padding: 8px 12px;
		font-weight: 600;
		color: var(--text-muted);
		background: var(--surface-muted);
		border-bottom: 1px solid var(--border);
		white-space: nowrap;
	}

	.download-table th.col-size,
	.download-table td.col-size {
		text-align: right;
		white-space: nowrap;
		font-variant-numeric: tabular-nums;
	}

	.download-table th.col-action,
	.download-table td.col-action {
		text-align: right;
		width: 1%;
		white-space: nowrap;
	}

	.download-table td {
		padding: 8px 12px;
		border-bottom: 1px solid var(--border);
		color: var(--text-primary);
		vertical-align: middle;
	}

	.download-table tbody tr:last-child td {
		border-bottom: none;
	}

	.download-table tbody tr:hover {
		background: var(--surface-hover);
	}

	.dump-filename {
		font-family: var(--font-mono);
		font-size: 11.5px;
		color: var(--text-primary);
		word-break: break-all;
	}

	.dump-dl-btn {
		height: 30px;
		padding: 0 10px;
		border-radius: var(--radius-control);
		border: 1px solid var(--border);
		background: var(--surface-solid);
		color: var(--text-primary);
		font: inherit;
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		display: inline-flex;
		align-items: center;
		gap: 5px;
		white-space: nowrap;
		text-decoration: none;
		transition:
			background 0.14s var(--ease-standard),
			border-color 0.14s var(--ease-standard);
	}

	.dump-dl-btn :global(svg) {
		width: 14px;
		height: 14px;
	}

	.dump-dl-btn:hover {
		background: var(--surface-hover);
		border-color: var(--border-strong);
	}

	.dump-dl-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.download-table-state {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
	}

	.download-table-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.download-body {
			padding: 14px 14px calc(14px + env(safe-area-inset-bottom));
		}

		.download-viewport-card {
			flex-direction: column;
			align-items: stretch;
		}

		.download-btn-primary {
			min-height: 44px;
			width: 100%;
		}

		.dump-dl-btn {
			min-height: 36px;
			padding: 0 8px;
		}

		.dump-dl-btn span {
			display: none;
		}

		.download-table th,
		.download-table td {
			padding: 10px 8px;
		}
	}
</style>
