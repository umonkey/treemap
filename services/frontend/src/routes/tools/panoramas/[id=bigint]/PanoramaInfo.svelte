<script lang="ts">
	import type { Panorama } from '$lib/api/panoramas';
	import { PanoramaInfoLogic } from './PanoramaInfo.svelte.ts';

	const { panorama }: { panorama: Panorama } = $props();
	const componentState = new PanoramaInfoLogic();
</script>

<div class="panorama-details">
	{#if componentState.error}
		<p class="error">Error: {componentState.error.description}</p>
	{/if}
	<table>
		<tbody>
			<tr>
				<th>Images:</th>
				<td>{panorama.image_count}</td>
			</tr>

			<tr>
				<th>Hints:</th>
				<td>
					<div class="hints-cell">
						<span>{panorama.hints_count ?? 0}</span>
						<button
							type="button"
							class="clear-link"
							disabled={componentState.isClearingHints ||
								!panorama.hints_count ||
								panorama.hints_count === 0}
							onclick={() => componentState.clearHints(panorama.id, panorama)}
						>
							{componentState.isClearingHints ? 'Clearing...' : 'Clear'}
						</button>
					</div>
				</td>
			</tr>

			<tr>
				<th>Processing job status</th>
				<td>
					{#if panorama.processing_status === 'FAILED'}
						<a href={`/tools/panoramas/${panorama.id}/comments`}>FAILED</a>
					{:else}
						{panorama.processing_status ?? 'unknown'}
					{/if}
				</td>
			</tr>

			{#if panorama.processing_time != null && panorama.processing_time > 0}
				<tr>
					<th>Processing time:</th>
					<td>{componentState.formatProcessingTime(panorama.processing_time)}</td>
				</tr>
			{/if}

			<tr>
				<th>Total file size:</th>
				<td>
					{componentState.formatFileSizeGb(panorama.file_size)}
				</td>
			</tr>
		</tbody>
	</table>
</div>

<style>
	.error {
		color: var(--color-danger);
	}

	.panorama-details table {
		width: 100%;
		border-collapse: collapse;
		margin-bottom: var(--space-xl);
	}

	.panorama-details th,
	.panorama-details td {
		padding: var(--space-sm) var(--space-md);
		border-bottom: 1px solid var(--color-sep);
		text-align: left;
		vertical-align: top;
	}

	.panorama-details th {
		width: 250px;
		font-weight: bold;
	}

	.hints-cell {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-md);
	}

	button.clear-link {
		background: none;
		border: none;
		padding: 0;
		margin: 0;
		font: inherit;
		font-size: var(--text-sm);
		line-height: inherit;
		color: var(--color-link);
		text-decoration: underline;
		cursor: pointer;
	}

	button.clear-link:hover:not(:disabled) {
		text-decoration: none;
	}

	button.clear-link:disabled {
		opacity: 0.4;
		cursor: default;
		text-decoration: none;
	}
</style>
