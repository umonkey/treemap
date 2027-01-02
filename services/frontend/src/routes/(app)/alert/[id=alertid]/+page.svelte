<script lang="ts">
	import { getContext } from 'svelte';
	import LikeButton from '$lib/components/LikeButton.svelte';
	import { handleShareAlert } from '$lib/hooks/shareAlert';
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import PaperPlaneIcon from '$lib/icons/PaperPlaneIcon.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import AlertSheet from './components/AlertSheet.svelte';
	import { locale } from './lang';
	import { ALERT_CONTEXT_KEY, type AlertLayoutState } from './layout.svelte.ts';
	import '$lib/styles/variables.css';

	const layoutState = getContext<AlertLayoutState>(ALERT_CONTEXT_KEY);
</script>

{#if layoutState.alert}
	{@const alert = layoutState.alert}

	<div class="detail-actions">
		<div class="detail-actions-primary">
			<LikeButton entityType="alert" entityId={alert.id} />
			<button type="button" class="action-btn" onclick={() => handleShareAlert(alert.id)}>
				<span class="btn-icon"><PaperPlaneIcon /></span>
				<span>{appLocale.actionShare()}</span>
			</button>
			{#if alert.editable}
				<a class="action-btn" href={routes.alertEdit(alert.id)}>
					<span class="btn-icon"><EditIcon /></span>
					<span>{appLocale.actionEdit()}</span>
				</a>
			{:else}
				<button type="button" class="action-btn" disabled>
					<span class="btn-icon"><EditIcon /></span>
					<span>{appLocale.actionEdit()}</span>
				</button>
			{/if}
		</div>
	</div>

	<div class="description" class:empty={!alert.description}>
		{alert.description || locale.noDescription()}
	</div>

	<AlertSheet {alert} />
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

		&:focus-visible {
			outline: 2px solid var(--accent);
			outline-offset: 2px;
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

	.description {
		padding: 10px 12px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-muted);
		font-size: var(--text-xs);
		line-height: 1.5;
		color: var(--text-primary);
		white-space: pre-wrap;
		word-break: break-word;

		&.empty {
			color: var(--text-muted);
		}
	}
</style>
