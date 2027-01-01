<script lang="ts">
	import { untrack } from 'svelte';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { PageState } from './page.svelte.ts';

	const pageState = new PageState();
	let query = $state('');

	const duplicates = $derived(pageState.data?.duplicates ?? []);
	const filtered = $derived.by(() => {
		const q = query.trim().toLowerCase();
		if (!q) return duplicates;
		return duplicates.filter(
			(dup) =>
				dup.from_id.toLowerCase().includes(q) ||
				dup.to_id.toLowerCase().includes(q) ||
				`${dup.from_id} ${dup.to_id}`.includes(q)
		);
	});

	$effect(() => {
		const cleanup = pageState.setup();
		untrack(() => pageState.reload());
		return cleanup;
	});
</script>

<svelte:head>
	<title>Merge duplicate trees — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="merge-title">Merge duplicate trees</h2>
	{#if !pageState.loading && !pageState.error}
		<span class="merge-count">{filtered.length}</span>
	{/if}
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
	<AuthWrapper permission="tree:delete">
		<div class="merge-modal">
			<div class="merge-toolbar">
				<input
					class="merge-search"
					type="search"
					placeholder="Filter by tree id…"
					aria-label="Filter duplicate trees"
					autocomplete="off"
					bind:value={query}
				/>
			</div>

			<div class="merge-intro">
				<p>
					This page lists trees that have been identified as duplicates, located within a meter of
					each other.
				</p>
				<p>
					Please enrich the target tree with data from the duplicate, then remove it (mark as gone).
				</p>
			</div>

			<div class="merge-table-wrap">
				{#if pageState.loading}
					<div class="merge-state" aria-busy="true">Checking…</div>
				{:else if pageState.error}
					<div class="merge-state error" role="alert">{pageState.error.description}</div>
				{:else if filtered.length > 0}
					<table class="merge-table">
						<thead>
							<tr>
								<th class="col-index">#</th>
								<th>From</th>
								<th>To</th>
								<th class="col-actions">Actions</th>
							</tr>
						</thead>
						<tbody>
							{#each filtered as dup, index (`${dup.from_id}-${dup.to_id}`)}
								<tr>
									<td class="col-index" data-label="#">{index + 1}</td>
									<td class="col-tree col-from" data-label="From">
										<a href={routes.treeDetails(dup.from_id)}>{dup.from_id}</a>
									</td>
									<td class="col-tree col-to" data-label="To">
										<a href={routes.treeDetails(dup.to_id)}>{dup.to_id}</a>
									</td>
									<td class="col-actions" data-label="Actions">
										<a class="merge-action" href={routes.toolsMergePair(dup.from_id, dup.to_id)}
											>Merge</a
										>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				{:else}
					<div class="merge-empty">
						{query.trim()
							? 'No matching duplicate trees.'
							: 'Congratulations, there are no duplicate trees!'}
					</div>
				{/if}
			</div>
		</div>
	</AuthWrapper>
</MapPanel>

<style>
	.merge-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.merge-count {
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

	.merge-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
		min-width: 0;
		width: 100%;
	}

	.merge-toolbar {
		flex: 0 0 auto;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
	}

	.merge-search {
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

	.merge-search:focus {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.merge-search::placeholder {
		color: var(--text-muted);
	}

	.merge-intro {
		flex: 0 0 auto;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.merge-intro p {
		margin: 0 0 6px;
	}

	.merge-intro p:last-child {
		margin-bottom: 0;
	}

	.merge-table-wrap {
		flex: 1 1 auto;
		min-height: 0;
		min-width: 0;
		overflow-y: auto;
		overflow-x: auto;
	}

	.merge-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.merge-table thead th {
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

	.merge-table tbody td {
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		vertical-align: middle;
		color: var(--text-primary);
	}

	.merge-table tbody tr:hover {
		background: var(--surface-hover);
	}

	.merge-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.col-index {
		width: 60px;
		color: var(--text-muted);
		font-variant-numeric: tabular-nums;
		text-align: right;
	}

	.merge-table th.col-index,
	.merge-table td.col-index {
		text-align: right;
	}

	.col-tree {
		font-family: var(--font-mono);
	}

	.col-tree a {
		color: inherit;
		text-decoration: none;
	}

	.col-tree a:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.col-actions {
		width: 1%;
		white-space: nowrap;
		text-align: right;
	}

	.merge-table th.col-actions,
	.merge-table td.col-actions {
		text-align: right;
	}

	.merge-action {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 30px;
		padding: 0 12px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.merge-action:hover {
		background: var(--surface-hover);
	}

	.merge-action:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.merge-state,
	.merge-empty {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.merge-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.merge-toolbar,
		.merge-intro {
			padding: 10px 14px;
		}

		.merge-table,
		.merge-table tbody,
		.merge-table tr,
		.merge-table td {
			display: block;
		}

		.merge-table thead {
			display: none;
		}

		.merge-table tbody tr {
			display: flex;
			flex-direction: column;
			gap: 6px;
			padding: 12px 14px;
			border-bottom: 1px solid var(--border);
		}

		.merge-table tbody tr:last-child {
			border-bottom: 0;
		}

		.merge-table tbody td {
			display: flex;
			align-items: center;
			justify-content: space-between;
			gap: 12px;
			padding: 0;
			border-bottom: 0;
			text-align: left;
			min-width: 0;
		}

		.merge-table tbody td::before {
			content: attr(data-label);
			flex: 0 0 auto;
			color: var(--text-muted);
			font-family: var(--font-sans);
			font-size: 11px;
			font-weight: 700;
			text-transform: uppercase;
			letter-spacing: 0.04em;
		}

		.merge-table tbody td.col-index {
			width: auto;
			text-align: left;
		}

		.merge-table tbody td.col-tree {
			overflow-wrap: anywhere;
			word-break: break-all;
			text-align: right;
		}

		.merge-table tbody td.col-actions {
			width: auto;
			justify-content: flex-end;
			padding-top: 4px;
		}

		.merge-table tbody td.col-actions::before {
			display: none;
		}

		.merge-action {
			min-height: 36px;
		}
	}
</style>
