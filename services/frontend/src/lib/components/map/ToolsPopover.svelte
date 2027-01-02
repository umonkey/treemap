<script lang="ts">
	import CloseOnEscape from '$lib/components/layout/CloseOnEscape.svelte';
	import AddAlertIcon from '$lib/icons/AddAlertIcon.svelte';
	import AddRowIcon from '$lib/icons/AddRowIcon.svelte';
	import AddTreeIcon from '$lib/icons/AddTreeIcon.svelte';
	import AddWaterIcon from '$lib/icons/AddWaterIcon.svelte';
	import DownloadDataIcon from '$lib/icons/DownloadDataIcon.svelte';
	import { authStore } from '$lib/stores/authStore.svelte';
	import DownloadDataDialog from './DownloadDataDialog.svelte';
	import { locale } from './ToolsPopover.lang';
	import { ToolsPopoverLogic, toolsPaths } from './ToolsPopover.svelte.ts';

	const componentState = new ToolsPopoverLogic();

	// The control stack creates its own stacking context; portal the popover so
	// it layers above detail panels.
	const portal = (node: HTMLElement) => {
		document.body.appendChild(node);
		return {
			destroy() {
				node.remove();
			}
		};
	};

	$effect(() => componentState.subscribe());
</script>

<button
	type="button"
	class="tools-btn"
	title={locale.tools()}
	aria-label={locale.tools()}
	aria-expanded={componentState.open}
	onclick={componentState.toggle}
>
	<svg
		width="16"
		height="16"
		viewBox="0 0 24 24"
		fill="none"
		stroke="currentColor"
		stroke-width="1.8"
		stroke-linecap="round"
		stroke-linejoin="round"
		aria-hidden="true"
	>
		<path d="M3.5 6.5 6.5 3.5l14 14-3 3-14-14Z" />
		<path d="M8.5 5.5 7 7M12 9l-1.5 1.5M15.5 12.5 14 14M19 16l-1.5 1.5" />
		<path d="m17 3 4 4-11.5 11.5L5 20l1.5-4.5L17 3Z" />
		<path d="m15 5 4 4" />
	</svg>
	<span>{locale.tools()}</span>
</button>

{#if componentState.open}
	<div use:portal>
		<CloseOnEscape onClose={componentState.close} />
		<button
			class="backdrop"
			type="button"
			aria-label={locale.tools()}
			onclick={componentState.close}
		></button>

		<aside class="tools-popover" aria-label={locale.toolsHeading()}>
			<div class="tools-section">
				<div class="popover-section-title">{locale.tools()}</div>
				<div class="tools-list">
					<button type="button" class="tool-item" onclick={componentState.openDownload}>
						<DownloadDataIcon />
						<span>{locale.download()}</span>
					</button>
				</div>
			</div>

			<div class="tools-section">
				<div class="popover-section-title">{locale.editMap()}</div>
				<div class="tools-list">
					{#if authStore.hasPermission('tree:create')}
						<a class="tool-item" href={toolsPaths.addTree()} onclick={componentState.close}>
							<AddTreeIcon />
							<span>{locale.addTree()}</span>
						</a>
						<a class="tool-item" href={toolsPaths.addRow()} onclick={componentState.close}>
							<AddRowIcon />
							<span>{locale.addRow()}</span>
						</a>
					{/if}
					{#if authStore.hasPermission('water:manage')}
						<a class="tool-item" href={toolsPaths.addWater()} onclick={componentState.close}>
							<AddWaterIcon />
							<span>{locale.addWater()}</span>
						</a>
					{/if}
					{#if authStore.hasPermission('alert:create')}
						<a class="tool-item" href={toolsPaths.addAlert()} onclick={componentState.close}>
							<AddAlertIcon />
							<span>{locale.addAlert()}</span>
						</a>
					{/if}
				</div>
			</div>
		</aside>
	</div>
{/if}

{#if componentState.downloadOpen}
	<DownloadDataDialog bounds={componentState.bounds} onClose={componentState.closeDownload} />
{/if}

<style>
	.tools-btn {
		display: inline-flex;
		flex-direction: row;
		align-items: center;
		justify-content: center;
		gap: 7px;
		width: auto;
		height: var(--control-size);
		padding: 0 14px 0 12px;
		border: 0;
		border-radius: var(--radius-control);
		background: var(--surface);
		backdrop-filter: var(--blur-surface);
		-webkit-backdrop-filter: var(--blur-surface);
		box-shadow: var(--shadow-md);
		color: var(--text-primary);
		font-size: var(--text-xs);
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background 0.15s,
			color 0.15s;
	}

	.tools-btn svg {
		width: 16px;
		height: 16px;
		flex: 0 0 auto;
	}

	.tools-btn:hover {
		background: var(--surface-hover);
	}

	.tools-btn:active {
		background: var(--surface-active);
	}

	.tools-btn[aria-expanded='true'] {
		color: var(--accent-text);
		background: var(--accent-soft);
	}

	.backdrop {
		position: fixed;
		inset: 0;
		z-index: var(--z-menu-backdrop);
		background: transparent;
		border: 0;
		padding: 0;
		cursor: default;
	}

	.tools-popover {
		position: fixed;
		bottom: calc(var(--map-edge) + env(safe-area-inset-bottom) + var(--control-size) + 8px);
		right: calc(var(--map-edge) + env(safe-area-inset-right));
		z-index: var(--z-menu);
		width: min(220px, calc(100vw - 24px));
		background: var(--surface);
		backdrop-filter: var(--blur-surface);
		-webkit-backdrop-filter: var(--blur-surface);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-lg);
		padding: 10px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.tools-section + .tools-section {
		border-top: 1px solid var(--border);
		padding-top: 10px;
	}

	.popover-section-title {
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.06em;
		color: var(--text-muted);
		margin-bottom: 8px;
	}

	.tools-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.tool-item {
		width: 100%;
		border: 0;
		background: transparent;
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		padding: 7px 8px;
		border-radius: var(--radius-control);
		display: flex;
		align-items: center;
		gap: 8px;
		cursor: pointer;
		text-align: left;
		text-decoration: none;
		transition: background 0.15s;
	}

	.tool-item:hover {
		background: var(--surface-hover);
	}

	.tool-item :global(svg) {
		width: 15px;
		height: 15px;
		color: var(--text-secondary);
		flex: 0 0 auto;
	}
</style>
