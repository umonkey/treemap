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
	<div class="icon-wrapper">
		<StreetViewIcon />
	</div>
	<div class="middle-cell">
		<div class="title">{title}</div>
		<div class="subtitle">
			{formatDate(createdAt)} · {status.toLowerCase().replaceAll('_', ' ')}
		</div>
	</div>
	<div class="right-cell">
		<CheckInput
			bind:value={visible}
			disabled={status !== 'SUCCESS'}
			onChange={(value) => componentState.updateVisibility(id, value)}
		/>
	</div>
</div>

<style>
	.panorama-header {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-muted);
	}

	.icon-wrapper {
		flex: 0 0 38px;
		width: 38px;
		height: 38px;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: var(--radius-control);
		background: var(--accent-soft);
		color: var(--accent-text);

		:global(svg) {
			width: 20px;
			height: 20px;
		}
	}

	.middle-cell {
		flex: 1 1 auto;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 1px;
	}

	.title {
		font-size: var(--text-sm);
		font-weight: 700;
		color: var(--text-primary);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.subtitle {
		font-size: 11px;
		color: var(--text-muted);
		font-variant-numeric: tabular-nums;
	}

	.right-cell {
		flex: 0 0 auto;
	}
</style>
