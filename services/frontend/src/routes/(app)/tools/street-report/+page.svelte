<script lang="ts">
	import { page } from '$app/stores';
	import Form from '$lib/ui/form/Form.svelte';
	import StreetInput from '$lib/ui/street-input/StreetInput.svelte';
	import { PageState } from './page.svelte';

	import { getStreetReportCSV } from '$lib/api/streets';
	import { routes } from '$lib/routes';
	import HeightReport from '$lib/ui/height-report/HeightReport.svelte';
	import SpeciesReport from '$lib/ui/species-report/SpeciesReport.svelte';
	import StateReport from '$lib/ui/state-report/StateReport.svelte';

	const pageState = new PageState();

	const address = $derived($page.url.searchParams.get('address'));

	$effect(() => {
		pageState.reload(address ?? null);
	});
</script>

<div class="report">
	<Form>
		<StreetInput value={address} onChange={pageState.handleStreetChange} />
	</Form>
</div>

{#if pageState.report}
	<div class="report">
		<h2>Report: {pageState.report.street}</h2>
		<p>
			There are {pageState.report.existing} trees, providing {Math.round(
				pageState.report.total_shade
			)} m² of shade, average {pageState.report.average_shade.toFixed(1)} m² per tree.
		</p>

		<div class="report-actions">
			<a class="report-btn secondary" href={routes.searchAddress(pageState.report.street)}
				>Open map</a
			>
			<a class="report-btn secondary" href={getStreetReportCSV(pageState.report.street)}
				>Download CSV</a
			>
		</div>

		<StateReport data={pageState.report.states} />
		<HeightReport data={pageState.report.heights} title="Trees by height" />
		<HeightReport data={pageState.report.crowns} title="Trees by crown diameter" />
		<HeightReport data={pageState.report.girths} title="Trees by trunk girth" />
		<SpeciesReport
			data={pageState.report.species}
			street={pageState.report.street}
			total={pageState.report.total}
		/>
	</div>
{/if}

<style>
	.report {
		padding: 0;
	}

	.report-actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.report-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 36px;
		padding: 0 14px;
		border: 1px solid transparent;
		border-radius: var(--radius-control);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard),
			color var(--duration-fast) var(--ease-standard);
	}

	.report-btn.secondary {
		border-color: var(--border-strong);
		background: var(--surface-solid);
		color: var(--text-primary);
	}

	.report-btn.secondary:hover {
		background: var(--surface-hover);
	}

	.report-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}
</style>
