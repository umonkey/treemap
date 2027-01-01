<script lang="ts">
	import { untrack } from 'svelte';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { getLanguageCode, locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { formatSize } from '$lib/utils/strings';
	import { ExportPage } from './page.svelte';
	import { locale } from './lang';

	const pageState = new ExportPage();
	const lang = $derived(getLanguageCode());

	$effect(() => {
		untrack(() => pageState.reload());
	});
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="export-title">{locale.downloadTitle()}</h2>
	{#if !pageState.loading}
		<span class="export-count">{pageState.data.length}</span>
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
	<div class="export-modal">
		<div class="export-intro">
			{#if lang === 'ru'}
				<p>
					Вы можете скачать всю базу данных (анонимизированную) одним файлом SQLite и делать с ней
					что угодно.
				</p>
				<p>
					Эти данные доступны под <a
						href="https://opendatacommons.org/licenses/odbl/1-0/"
						target="_blank"
						rel="noopener noreferrer">Open Database License (ODbL) v1.0</a
					>. Пожалуйста, при использовании укажите «Tree Map» и «OpenStreetMap contributors». Любая
					производная база данных должна распространяться под этой же лицензией.
				</p>
			{:else if lang === 'hy'}
				<p>
					Դուք կարող եք ներբեռնել ամբողջ տվյալների բազան (անանունացված) որպես մեկ SQLite ֆայլ և անել
					դրա հետ այն, ինչ ցանկանում եք:
				</p>
				<p>
					Այս տվյալները հասանելի են <a
						href="https://opendatacommons.org/licenses/odbl/1-0/"
						target="_blank"
						rel="noopener noreferrer">Open Database License (ODbL) v1.0</a
					>-ի ներքո: Խնդրում ենք նշել «Tree Map»-ը և «OpenStreetMap contributors»-ին: Ցանկացած
					ածանցյալ տվյալների բազա պետք է տարածվի նույն լիցենզիայի ներքո:
				</p>
			{:else}
				<p>
					You can download the whole database (anonymized) as a single SQLite file and do whatever
					you want with it.
				</p>
				<p>
					This data is available under the <a
						href="https://opendatacommons.org/licenses/odbl/1-0/"
						target="_blank"
						rel="noopener noreferrer">Open Database License (ODbL) v1.0</a
					>. Please attribute "Tree Map" and "OpenStreetMap contributors". Any derived database must
					be shared under the same license.
				</p>
			{/if}
		</div>

		<div class="export-table-wrap">
			{#if pageState.loading}
				<div class="export-state" aria-busy="true">{locale.loading()}</div>
			{:else if pageState.error}
				<div class="export-state error" role="alert">
					{locale.error(pageState.error.description)}
				</div>
			{:else if pageState.data.length === 0}
				<div class="export-empty">{locale.noExports()}</div>
			{:else}
				<table class="export-table">
					<thead>
						<tr>
							<th>{locale.file()}</th>
							<th class="col-size">{locale.size()}</th>
						</tr>
					</thead>
					<tbody>
						{#each pageState.data as file (file.name)}
							<tr>
								<td class="col-file">
									<a href={file.url} download>{file.name}</a>
								</td>
								<td class="col-size">{formatSize(file.size)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{/if}
		</div>
	</div>
</MapPanel>

<style>
	.export-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.export-count {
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

	.export-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.export-intro {
		flex: 0 0 auto;
		padding: 12px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.export-intro p {
		margin: 0 0 6px;
	}

	.export-intro p:last-child {
		margin-bottom: 0;
	}

	.export-intro a {
		color: var(--accent-text);
		font-weight: 600;
		text-decoration: underline;
	}

	.export-table-wrap {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		overflow-x: auto;
	}

	.export-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.export-table thead th {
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

	.export-table thead th.col-size {
		text-align: right;
	}

	.export-table tbody td {
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		vertical-align: middle;
		color: var(--text-primary);
	}

	.export-table tbody tr:hover {
		background: var(--surface-hover);
	}

	.export-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.col-file {
		font-weight: 600;
	}

	.col-file a {
		color: inherit;
		text-decoration: none;
	}

	.col-file a:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.col-size {
		width: 120px;
		text-align: right;
		white-space: nowrap;
		color: var(--text-secondary);
		font-variant-numeric: tabular-nums;
	}

	.export-state,
	.export-empty {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.export-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.export-intro {
			padding: 10px 14px;
		}

		.export-table thead th,
		.export-table tbody td {
			padding-left: 14px;
			padding-right: 14px;
		}
	}
</style>
