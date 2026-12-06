<script lang="ts">
	import StreetViewIcon from '$lib/icons/StreetViewIcon.svelte';
	import { formatDate } from '$lib/utils/strings';
	import CheckInput from '$lib/ui/check-input/CheckInput.svelte';
	import { componentState } from './PanoramaHeader.svelte.ts';

	let {
		id,
		title,
		createdAt,
		status,
		visible = $bindable(false)
	}: {
		id: string;
		title: string;
		createdAt: number;
		status: string;
		visible: boolean;
	} = $props();
</script>

<div class="panorama-header">
	<div class="left-cell">
		<div class="icon-wrapper">
			<StreetViewIcon />
		</div>
	</div>
	<div class="middle-cell">
		<div class="title">{title}</div>
		<div class="subtitle">{formatDate(createdAt)} - {status}</div>
	</div>
	<div class="right-cell">
		<CheckInput
			bind:value={visible}
			onChange={(v) => componentState.updateVisibility(id, v)}
			disabled={status != 'SUCCESS'}
		/>
	</div>
</div>

<style>
	.panorama-header {
		display: flex;
		align-items: center;
		background: var(--color-surface-1);
		border-radius: var(--radius-lg);
		padding: var(--space-sm) var(--space-md);
		gap: var(--space-md);
	}

	.left-cell {
		width: 48px;
		height: 48px;
		min-width: 48px;
		min-height: 48px;
		background: var(--color-bg);
		border-radius: var(--radius-md);
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.icon-wrapper {
		width: 24px;
		height: 24px;
	}

	.middle-cell {
		flex-grow: 1;
		display: flex;
		flex-direction: column;
		gap: var(--space-xs);
		min-width: 0;
	}

	.title {
		font-weight: bold;
		font-size: var(--text-md);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.subtitle {
		font-size: var(--text-xs);
		color: var(--color-text-muted);
	}

	.right-cell {
		display: flex;
		align-items: center;
		padding-left: var(--space-md);
		font-weight: bold;
		font-size: var(--text-sm);
		min-width: 3rem;
		justify-content: center;
	}
</style>
