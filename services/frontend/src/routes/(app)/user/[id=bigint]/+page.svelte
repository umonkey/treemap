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
		Boolean(
			layoutState.userWithRights && authStore.value?.user.id === layoutState.userWithRights.user.id
		)
	);
</script>

{#if layoutState.userWithRights}
	{@const { user, roles } = layoutState.userWithRights}

	<div class="action-row">
		<LikeButton entityType="user" entityId={user.id} />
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
		<button type="button" class="action-btn" onclick={() => handleShareUser(user.id)}>
			<span class="btn-icon"><PaperPlaneIcon /></span>
			<span>{locale.actionShare()}</span>
		</button>
	</div>

	<table class="details-table">
		<tbody>
			<tr>
				<th>{locale.nameLabel()}</th>
				<td>{user.name}</td>
			</tr>
			<tr>
				<th>{locale.objectIdLabel()}</th>
				<td>
					<CopyableText value={user.id} title={locale.copyId()} />
				</td>
			</tr>
			<tr>
				<th>{locale.rolesLabel()}</th>
				<td>{roles.join(', ')}</td>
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
	.action-row {
		display: flex;
		flex-direction: row;
		gap: var(--space-md);
	}

	.action-btn {
		flex: 1 1 0;
		min-width: 0;
		display: flex;
		flex-direction: row;
		align-items: center;
		justify-content: center;
		gap: var(--space-xs);
		height: 30px;
		padding: 0 var(--space-sm);
		box-sizing: border-box;
		border-radius: var(--radius-md);
		border: 1px solid var(--color-sep);
		background-color: var(--color-surface-2);
		color: var(--color-text);
		font: inherit;
		font-size: var(--text-xs);
		font-weight: 500;
		text-decoration: none;
		cursor: pointer;

		&:hover:not(:disabled) {
			background-color: var(--color-surface-3);
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}
	}

	.btn-icon {
		width: 15px;
		height: 15px;
		flex-shrink: 0;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.details-table {
		width: 100%;
		border-collapse: separate;
		border-spacing: 0;
		border: 1px solid var(--color-sep);
		border-radius: var(--radius-md);
		overflow: hidden;
		font-size: var(--text-sm);
	}

	tr:not(:last-child) th,
	tr:not(:last-child) td {
		border-bottom: 1px solid var(--color-sep);
	}

	th {
		padding: var(--space-sm) var(--space-md);
		text-align: left;
		font-weight: 500;
		color: var(--color-text-muted);
		white-space: nowrap;
		vertical-align: top;
	}

	td {
		padding: var(--space-sm) var(--space-md);
		text-align: right;
		color: var(--color-text);
		vertical-align: top;
	}

	.numeric {
		font-variant-numeric: tabular-nums;
	}
</style>
