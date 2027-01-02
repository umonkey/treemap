<script lang="ts">
	import { untrack } from 'svelte';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { formatDate, shortenDisplayName } from '$lib/utils/strings';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		const cleanup = pageState.setup();
		untrack(() => pageState.reload());
		return cleanup;
	});
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="alerts-title">{locale.heading()}</h2>
	<span class="alerts-count">{pageState.filteredAlerts.length}</span>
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
	<AuthWrapper permission="alert:manage">
		<div class="alerts-modal">
			<div class="alerts-toolbar">
				<input
					class="alerts-search"
					type="search"
					placeholder={locale.filterPlaceholder()}
					aria-label={locale.filterLabel()}
					autocomplete="off"
					bind:value={pageState.query}
				/>
			</div>

			<div class="alerts-table-wrap">
				{#if pageState.isLoading}
					<div class="alerts-state" aria-busy="true">{locale.loading()}</div>
				{:else if pageState.error}
					<div class="alerts-state error" role="alert">
						{locale.error(pageState.error.description)}
					</div>
				{:else if pageState.filteredAlerts.length > 0}
					<table class="alerts-table">
						<thead>
							<tr>
								<th class="col-date">{locale.date()}</th>
								<th class="col-reporter">{locale.reporter()}</th>
								<th class="col-description">{locale.description()}</th>
							</tr>
						</thead>
						<tbody>
							{#each pageState.filteredAlerts as alert (alert.id)}
								{@const reporter = pageState.reporter(alert)}
								<tr>
									<td class="col-date">
										<a href={routes.toolsAlert(alert.id)}>{formatDate(alert.created_at)}</a>
									</td>
									<td class="col-reporter">
										{#if reporter}
											<a href={routes.userDetails(reporter.id)}>
												{shortenDisplayName(reporter.name)}
											</a>
										{:else if alert.source === 'telegram' && alert.username}
											<a href={`https://t.me/${alert.username}`} target="_blank" rel="noreferrer"
												>@{alert.username}</a
											>
										{:else}
											{locale.unknownReporter()}
										{/if}
									</td>
									<td class="col-description" title={alert.description || locale.noDescription()}>
										{alert.description || locale.noDescription()}
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				{:else}
					<div class="alerts-empty">
						{pageState.query.trim() ? locale.noMatches() : locale.noAlerts()}
					</div>
				{/if}
			</div>
		</div>
	</AuthWrapper>
</MapPanel>

<style>
	.alerts-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.alerts-count {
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

	.alerts-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.alerts-toolbar {
		flex: 0 0 auto;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
	}

	.alerts-search {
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

	.alerts-search:focus {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.alerts-search::placeholder {
		color: var(--text-muted);
	}

	.alerts-table-wrap {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		overflow-x: auto;
	}

	.alerts-table {
		width: 100%;
		table-layout: fixed;
		border-collapse: collapse;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.alerts-table thead th {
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

	.alerts-table tbody td {
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		vertical-align: top;
		color: var(--text-primary);
	}

	.alerts-table tbody tr:hover {
		background: var(--surface-hover);
	}

	.alerts-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.col-date {
		width: 108px;
		white-space: nowrap;
		color: var(--text-secondary);
		font-variant-numeric: tabular-nums;
	}

	.col-date a {
		color: inherit;
		text-decoration: none;
	}

	.col-date a:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.col-reporter {
		width: 150px;
		white-space: nowrap;
		font-weight: 600;
	}

	.col-reporter a {
		color: inherit;
		text-decoration: none;
	}

	.col-reporter a:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.col-description {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.alerts-state,
	.alerts-empty {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.alerts-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.alerts-toolbar {
			padding: 10px 14px;
		}

		.alerts-table thead th,
		.alerts-table tbody td {
			box-sizing: border-box;
			padding-left: 10px;
			padding-right: 10px;
		}

		.col-date {
			width: 94px;
		}

		.col-reporter {
			width: 80px;
			overflow: hidden;
			text-overflow: ellipsis;
		}

		.alerts-table tbody td.col-description {
			white-space: normal;
			overflow: visible;
			text-overflow: clip;
			overflow-wrap: anywhere;
		}
	}
</style>
