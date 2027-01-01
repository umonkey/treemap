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
		font-size: var(--text-xs);
		margin: 0 0 8px;
	}

	.panorama-details table {
		width: 100%;
		border-collapse: collapse;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		overflow: hidden;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.panorama-details th,
	.panorama-details td {
		padding: 9px 14px;
		border-bottom: 1px solid var(--border);
		text-align: left;
		vertical-align: top;
	}

	.panorama-details tr:last-child th,
	.panorama-details tr:last-child td {
		border-bottom: 0;
	}

	.panorama-details th {
		width: 240px;
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		background: var(--surface-muted);
	}

	.panorama-details td {
		color: var(--text-primary);
	}

	.panorama-details td a {
		color: var(--accent-text);
		font-weight: 600;
		text-decoration: none;
	}

	.panorama-details td a:hover {
		text-decoration: underline;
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
		font-size: inherit;
		line-height: inherit;
		color: var(--accent-text);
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
