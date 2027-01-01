<script lang="ts">
	import { page } from '$app/state';
	import { formatSize } from '$lib/utils/strings';
	import { locale } from '../lang';
	import { PageState } from './page.svelte.ts';

	const id = $derived(page.params.id as string);
	const pageState = new PageState();

	$effect(() => {
		pageState.reload(id);
	});
</script>

<article>
	{#if pageState.isLoading}
		<p aria-busy="true">{locale.loading()}</p>
	{:else if pageState.error}
		<p class="error" role="alert">{locale.error(pageState.error.description)}</p>
	{:else if pageState.sortedFiles.length > 0}
		<table>
			<thead>
				<tr>
					<th>{locale.name()}</th>
					<th class="col-size">{locale.size()}</th>
				</tr>
			</thead>
			<tbody>
				{#each pageState.sortedFiles as file (file.name)}
					<tr>
						<td>
							{#if file.url}
								<a href={file.url} target="_blank" rel="noopener noreferrer">{file.name}</a>
							{:else}
								{file.name}
							{/if}
						</td>
						<td class="col-size">{formatSize(file.size)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{:else}
		<p>{locale.noFiles()}</p>
	{/if}
</article>

<style>
	article {
		margin-top: 0;
	}

	table {
		width: 100%;
		border-collapse: collapse;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		overflow: hidden;
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: var(--text-xs);
	}

	th,
	td {
		padding: 8px 14px;
		border-bottom: 1px solid var(--border);
		text-align: left;
		vertical-align: top;
	}

	tbody tr:last-child td {
		border-bottom: 0;
	}

	th {
		font-family: inherit;
		font-size: 11px;
		font-weight: 700;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--text-muted);
		background: var(--surface-muted);
	}

	td {
		color: var(--text-primary);
	}

	td a {
		color: var(--accent-text);
		text-decoration: none;
	}

	td a:hover {
		text-decoration: underline;
	}

	.col-size {
		white-space: nowrap;
		text-align: right;
		font-variant-numeric: tabular-nums;
	}

	.error {
		color: var(--color-danger);
		font-size: var(--text-xs);
	}
</style>
