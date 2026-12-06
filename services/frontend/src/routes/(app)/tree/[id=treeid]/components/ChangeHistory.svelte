<script lang="ts">
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { format, load } from './ChangeHistory';

	const {
		id,
		name,
		limit = 10
	}: {
		id: string;
		name: string;
		limit?: number;
	} = $props();

	const { loading, error, history } = $derived(load(id, name, limit));

	const className = $derived(`change-list ${name}`);
</script>

<div class={className}>
	{#if $loading}
		<p>Loading change history...</p>
	{:else if $error}
		<p>Error loading change history.</p>
	{:else if $history.length > 0}
		<h2>Recent changes:</h2>
		<table>
			<tbody>
				{#each format($history) as change}
					<tr>
						<td>{change.date}</td>
						<td>{change.value}</td>
						<td>
							{#if change.authorId}
								<a href={routes.userDetails(change.authorId)}>{change.author}</a>
							{:else}
								{change.author}
							{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{:else}
		<p>{locale.noChangeHistory()}</p>
	{/if}
</div>

<style>
	h2 {
		font-size: 125%;
		font-weight: 400;
		margin: var(--space-sm) 0;
	}

	table {
		display: table;
		border-spacing: 0;

		td {
			padding: var(--space-xs) var(--size-4) var(--space-xs) 0;
		}
	}

	.change-list {
		width: 100%;
		overflow-x: hidden;
	}

	.change-list.height td:nth-child(2) {
		text-align: right;
	}
</style>
