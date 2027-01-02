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
	import Button from '$lib/ui/button/Button.svelte';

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
			<Button type="secondary" link={routes.searchAddress(pageState.report.street)}>
				Open map
			</Button>
			<Button type="secondary" link={getStreetReportCSV(pageState.report.street)}>
				Download CSV
			</Button>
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
</style>
