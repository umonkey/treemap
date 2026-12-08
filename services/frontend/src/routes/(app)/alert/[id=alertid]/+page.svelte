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

	<div class="action-row">
		<LikeButton entityType="alert" entityId={alert.id} />
		<button type="button" class="action-btn" onclick={() => handleShareAlert(alert.id)}>
			<span class="btn-icon"><PaperPlaneIcon /></span>
			<span>{appLocale.actionShare()}</span>
		</button>
	</div>

	<div class="description" class:empty={!alert.description}>
		{alert.description || locale.noDescription()}
	</div>

	<AlertSheet {alert} />

	<div class="action-row">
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
{/if}

<style>
	.description {
		padding: var(--space-sm) var(--space-md);
		border: 1px solid var(--color-sep);
		border-radius: var(--radius-md);
		font-size: var(--text-sm);
		line-height: 1.5;
		color: var(--color-text);
		white-space: pre-wrap;
		word-break: break-word;

		&.empty {
			color: var(--color-text-muted);
		}
	}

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
		background-color: var(--action-btn-bg, var(--color-surface-2));
		color: var(--color-text);
		font: inherit;
		font-size: var(--text-xs);
		font-weight: 500;
		text-decoration: none;
		cursor: pointer;

		&:hover:not(:disabled) {
			background-color: var(--action-btn-hover-bg, var(--color-surface-3));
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
</style>
