<script lang="ts">
	import { getContext } from 'svelte';
	import CopyableText from '$lib/components/CopyableText.svelte';
	import UserHeatMap from '$lib/components/heat/UserHeatMap.svelte';
	import LikeButton from '$lib/components/LikeButton.svelte';
	import { handleShareUser } from '$lib/hooks/shareUser';
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import PaperPlaneIcon from '$lib/icons/PaperPlaneIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { USER_CONTEXT_KEY, type UserLayoutState } from './layout.svelte.ts';
	import '$lib/styles/variables.css';

	const layoutState = getContext<UserLayoutState>(USER_CONTEXT_KEY);

	const isOwnProfile = $derived(
		Boolean(layoutState.user && authStore.value?.user.id === layoutState.user.id)
	);
</script>

{#if layoutState.user}
	{@const user = layoutState.user}

	<div class="detail-actions">
		<div class="detail-actions-primary">
			<LikeButton entityType="user" entityId={user.id} />
			<button type="button" class="action-btn" onclick={() => handleShareUser(user.id)}>
				<span class="btn-icon"><PaperPlaneIcon /></span>
				<span>{locale.actionShare()}</span>
			</button>
			{#if isOwnProfile}
				<a class="action-btn" href={routes.settings()}>
					<span class="btn-icon"><EditIcon /></span>
					<span>{locale.actionEdit()}</span>
				</a>
			{:else}
				<button type="button" class="action-btn" disabled>
					<span class="btn-icon"><EditIcon /></span>
					<span>{locale.actionEdit()}</span>
				</button>
			{/if}
		</div>
	</div>

	<table class="details-table">
		<tbody>
			<tr>
				<th>{locale.nameLabel()}</th>
				<td>{user.name}</td>
			</tr>
			<tr>
				<th>{locale.objectIdLabel()}</th>
				<td class="mono">
					<CopyableText value={user.id} title={locale.copyId()} />
				</td>
			</tr>
			<tr>
				<th>{locale.treesAddedLabel()}</th>
				<td class="numeric">{user.trees_count}</td>
			</tr>
			<tr>
				<th>{locale.commentsAddedLabel()}</th>
				<td class="numeric">{user.comments_count}</td>
			</tr>
		</tbody>
	</table>

	<UserHeatMap id={user.id} />
{/if}

<style>
	.detail-actions {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.detail-actions-primary {
		display: grid;
		grid-template-columns: 1fr 1fr 1fr;
		gap: 6px;
	}

	.action-btn {
		display: flex;
		flex-direction: row;
		align-items: center;
		justify-content: center;
		gap: 4px;
		min-width: 0;
		height: 32px;
		padding: 0 5px;
		box-sizing: border-box;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font: inherit;
		font-size: 11px;
		font-weight: 600;
		line-height: 1;
		white-space: nowrap;
		overflow: hidden;
		text-decoration: none;
		cursor: pointer;
		transition:
			background 0.14s var(--ease-standard),
			border-color 0.14s var(--ease-standard),
			color 0.14s var(--ease-standard);

		&:hover:not(:disabled) {
			background: var(--surface-hover);
			border-color: var(--border-strong);
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}
	}

	.btn-icon {
		width: 13px;
		height: 13px;
		flex: 0 0 auto;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--text-secondary);

		:global(svg) {
			width: 13px;
			height: 13px;
		}
	}

	.action-btn:hover:not(:disabled) .btn-icon {
		color: inherit;
	}

	.details-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-xs);
	}

	tr + tr th,
	tr + tr td {
		border-top: 1px solid var(--border);
	}

	th {
		width: 38%;
		padding: 7px 6px 7px 0;
		text-align: left;
		font-weight: 500;
		color: var(--text-muted);
		white-space: nowrap;
		vertical-align: top;
	}

	td {
		padding: 7px 0;
		text-align: right;
		color: var(--text-primary);
		font-weight: 500;
		vertical-align: top;
	}

	td.mono {
		font-family: var(--font-mono);
		font-size: 11px;
	}

	.numeric {
		font-variant-numeric: tabular-nums;
	}
</style>
