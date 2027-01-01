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
</script>

<div class="change-list">
	<div class="subhead">{locale.changeHistory()}</div>
	<table class="metric-history-table">
		<thead>
			<tr>
				<th>{locale.columnDate()}</th>
				<th>{locale.columnValue()}</th>
				<th>{locale.columnUser()}</th>
			</tr>
		</thead>
		<tbody>
			{#if $loading}
				<tr>
					<td colspan="3" class="message">Loading change history...</td>
				</tr>
			{:else if $error}
				<tr>
					<td colspan="3" class="message">Error loading change history.</td>
				</tr>
			{:else if $history.length > 0}
				{#each format($history) as change}
					<tr>
						<td>{change.date}</td>
						<td class="mh-val">{change.value}</td>
						<td class="mh-user">
							{#if change.authorId}
								<a href={routes.userDetails(change.authorId)}>{change.author}</a>
							{:else}
								{change.author}
							{/if}
						</td>
					</tr>
				{/each}
			{:else}
				<tr>
					<td colspan="3" class="message">{locale.noChangeHistory()}</td>
				</tr>
			{/if}
		</tbody>
	</table>
</div>

<style>
	.change-list {
		width: 100%;
		overflow-x: hidden;
	}

	.subhead {
		margin: 0 0 8px;
		font-size: var(--text-xs);
		font-weight: 700;
		color: var(--text-secondary);
		text-transform: uppercase;
		letter-spacing: 0.03em;
	}

	.metric-history-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-xs);
		line-height: 1.2;
	}

	.metric-history-table th {
		text-align: left;
		padding: 4px 6px;
		font-size: 11px;
		font-weight: 700;
		color: var(--text-muted);
		border-bottom: 1px solid var(--border-strong);
	}

	.metric-history-table td {
		padding: 5px 6px;
		border-bottom: 1px solid var(--border);
		color: var(--text-primary);
		font-variant-numeric: tabular-nums;
	}

	.metric-history-table tr:last-child td {
		border-bottom: 0;
	}

	.metric-history-table td.mh-val {
		font-weight: 600;
	}

	.metric-history-table td.mh-user {
		color: var(--text-secondary);
	}

	.metric-history-table td.mh-user a {
		color: inherit;
	}

	.metric-history-table td.message {
		color: var(--text-muted);
		text-align: left;
	}
</style>
