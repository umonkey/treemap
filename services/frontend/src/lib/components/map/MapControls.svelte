<script lang="ts">
	import CloseOnEscape from '$lib/components/layout/CloseOnEscape.svelte';
	import CheckIcon from '$lib/icons/CheckIcon.svelte';
	import LayersIcon from '$lib/icons/Layers.svelte';
	import LocateButton from './LocateButton.svelte';
	import ToolsPopover from './ToolsPopover.svelte';
	import { locale } from './LayerSelector.lang';
	import { MapControlsLogic } from './MapControls.svelte.ts';

	const componentState = new MapControlsLogic();

	$effect(() => componentState.layers.init());
	$effect(() => componentState.syncRotation());
</script>

<div class="corner top-right">
	<div class="control-stack">
		<button
			type="button"
			class="icon-btn"
			title="Layers"
			aria-label="Layers"
			aria-expanded={componentState.layers.open}
			onclick={componentState.layers.toggle}
		>
			<LayersIcon />
		</button>
		<LocateButton standalone />
		<button
			type="button"
			class="icon-btn"
			title="Reset compass north"
			aria-label="Reset compass north"
			onclick={componentState.resetNorth}
		>
			<svg
				class="compass-glyph"
				width="20"
				height="20"
				viewBox="0 0 24 24"
				fill="none"
				style:transform="rotate({componentState.rotation * -1}deg)"
				aria-hidden="true"
			>
				<polygon points="12,3 15.2,12 12,10.8 8.8,12" fill="var(--color-danger)" />
				<polygon points="12,21 15.2,12 12,13.2 8.8,12" fill="var(--text-muted)" />
			</svg>
		</button>
	</div>
</div>

{#if componentState.layers.open}
	<CloseOnEscape onClose={componentState.layers.close} />
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div
		class="backdrop"
		onclick={componentState.layers.handleBackdropClick}
		oncontextmenu={componentState.layers.handleBackdropContextMenu}
	>
		<aside class="popover" aria-label={locale.layerLayers()}>
			<div>
				<div class="popover-section-title">{locale.layerMapStyle()}</div>
				<div class="segmented" role="group" aria-label={locale.layerMapStyle()}>
					<button
						type="button"
						aria-pressed={componentState.layers.base === 'light'}
						onclick={() => componentState.layers.setBase('light')}>{locale.baseLight()}</button
					>
					<button
						type="button"
						aria-pressed={componentState.layers.base === 'basic'}
						onclick={() => componentState.layers.setBase('basic')}>{locale.baseDetails()}</button
					>
					<button
						type="button"
						aria-pressed={componentState.layers.base === 'google'}
						onclick={() => componentState.layers.setBase('google')}>{locale.baseSatellite()}</button
					>
				</div>
			</div>

			<div>
				<div class="popover-section-title">{locale.layerOverlays()}</div>
				<div class="toggle-list">
					<label class="toggle-row">
						<span>{locale.layerDrone()}</span>
						<span class="toggle-input">
							<input
								type="checkbox"
								checked={componentState.layers.drone}
								onchange={componentState.layers.toggleDrone}
							/>
							<CheckIcon />
						</span>
					</label>
					<label class="toggle-row">
						<span>{locale.layerPanoramas()}</span>
						<span class="toggle-input">
							<input
								type="checkbox"
								checked={componentState.layers.panoramas}
								onchange={componentState.layers.togglePanoramas}
							/>
							<CheckIcon />
						</span>
					</label>
					<label class="toggle-row">
						<span>{locale.layerTreeHints()}</span>
						<span class="toggle-input">
							<input
								type="checkbox"
								checked={componentState.layers.treeHints}
								onchange={componentState.layers.toggleTreeHints}
							/>
							<CheckIcon />
						</span>
					</label>
					<label class="toggle-row">
						<span>{locale.layerWater()}</span>
						<span class="toggle-input">
							<input
								type="checkbox"
								checked={componentState.layers.water}
								onchange={componentState.layers.toggleWater}
							/>
							<CheckIcon />
						</span>
					</label>
					<label class="toggle-row">
						<span>{locale.layerAlerts()}</span>
						<span class="toggle-input">
							<input
								type="checkbox"
								checked={componentState.layers.alerts}
								onchange={componentState.layers.toggleAlerts}
							/>
							<CheckIcon />
						</span>
					</label>
				</div>
			</div>

			<div>
				<div class="popover-section-title">{locale.layerOptions()}</div>
				<div class="toggle-list">
					<label class="toggle-row">
						<span>{locale.optionCenter()}</span>
						<span class="toggle-input">
							<input
								type="checkbox"
								checked={componentState.layers.center}
								onchange={componentState.layers.toggleCenter}
							/>
							<CheckIcon />
						</span>
					</label>
					<label class="toggle-row" class:disabled={!componentState.layers.center}>
						<span>{locale.optionStickyPoints()}</span>
						<span class="toggle-input">
							<input
								type="checkbox"
								checked={componentState.layers.stickyPoints}
								disabled={!componentState.layers.center}
								onchange={componentState.layers.toggleStickyPoints}
							/>
							<CheckIcon />
						</span>
					</label>
					<label class="toggle-row">
						<span>{locale.optionGenus()}</span>
						<span class="toggle-input">
							<input
								type="checkbox"
								checked={componentState.layers.genus}
								onchange={componentState.layers.toggleGenus}
							/>
							<CheckIcon />
						</span>
					</label>
				</div>
			</div>
		</aside>
	</div>
{/if}

<div class="corner bottom-right">
	<div class="control-stack">
		<button
			type="button"
			class="icon-btn"
			title="Zoom in"
			aria-label="Zoom in"
			onclick={componentState.zoomIn}
		>
			<svg
				class="zoom-icon"
				width="18"
				height="18"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				stroke-linecap="round"
				aria-hidden="true"
			>
				<path d="M12 5v14M5 12h14" />
			</svg>
		</button>
		<button
			type="button"
			class="icon-btn"
			title="Zoom out"
			aria-label="Zoom out"
			onclick={componentState.zoomOut}
		>
			<svg
				class="zoom-icon"
				width="18"
				height="18"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				stroke-linecap="round"
				aria-hidden="true"
			>
				<path d="M5 12h14" />
			</svg>
		</button>
	</div>

	<ToolsPopover />
</div>

<style>
	.corner {
		position: fixed;
		z-index: var(--z-controls);
		pointer-events: none;
	}

	.corner > :global(*) {
		pointer-events: auto;
	}

	.top-right {
		top: calc(var(--map-edge) + env(safe-area-inset-top));
		right: calc(var(--map-edge) + env(safe-area-inset-right));
	}

	.bottom-right {
		bottom: calc(var(--map-edge) + env(safe-area-inset-bottom));
		right: calc(var(--map-edge) + env(safe-area-inset-right));
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 8px;
	}

	.control-stack {
		display: flex;
		flex-direction: column;
		background: var(--surface);
		backdrop-filter: var(--blur-surface);
		-webkit-backdrop-filter: var(--blur-surface);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-md);
		overflow: hidden;
	}

	.icon-btn {
		width: var(--control-size);
		height: var(--control-size);
		border: 0;
		background: transparent;
		color: var(--text-primary);
		display: grid;
		place-items: center;
		cursor: pointer;
		padding: 0;
		transition:
			background 0.15s,
			color 0.15s;

		:global(svg) {
			width: 19px;
			height: 19px;
		}
	}

	.icon-btn:hover {
		background: var(--surface-hover);
	}

	.icon-btn:active {
		background: var(--surface-active);
	}

	.icon-btn[aria-expanded='true'] {
		color: var(--accent-text);
		background: var(--accent-soft);
	}

	.icon-btn + :global(*) {
		border-top: 1px solid var(--border);
	}

	.icon-btn .zoom-icon {
		width: 18px;
		height: 18px;
	}

	.icon-btn .compass-glyph {
		width: 20px;
		height: 20px;
	}

	.compass-glyph {
		transition: transform 0.2s var(--ease-standard);
	}

	.backdrop {
		position: fixed;
		inset: 0;
		z-index: calc(var(--z-popover) - 1);
	}

	.popover {
		position: fixed;
		top: calc(var(--map-edge) + env(safe-area-inset-top));
		right: calc(var(--map-edge) + env(safe-area-inset-right) + var(--control-size) + 10px);
		z-index: var(--z-popover);
		width: min(272px, calc(100vw - 88px));
		background: var(--surface);
		backdrop-filter: var(--blur-surface);
		-webkit-backdrop-filter: var(--blur-surface);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-lg);
		padding: 14px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.popover-section-title {
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.06em;
		color: var(--text-muted);
		margin-bottom: 8px;
	}

	.segmented {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		background: var(--surface-muted);
		padding: 3px;
		border-radius: var(--radius-full);
		border: 1px solid var(--border);
		gap: 2px;

		button {
			border: 0;
			background: transparent;
			padding: 6px 4px;
			font-size: var(--text-xs);
			font-weight: 600;
			color: var(--text-secondary);
			border-radius: var(--radius-full);
			cursor: pointer;
		}

		button[aria-pressed='true'] {
			background: var(--surface-solid);
			color: var(--text-primary);
			box-shadow: var(--shadow-sm);
		}
	}

	.toggle-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.toggle-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 7px 6px;
		border-radius: var(--radius-sm);
		cursor: pointer;
		font-size: var(--text-sm);
		color: var(--text-primary);
	}

	.toggle-row:hover {
		background: var(--surface-hover);
	}

	.toggle-row.disabled {
		opacity: 0.5;
	}

	.toggle-input {
		position: relative;
		display: grid;
		place-items: center;
		flex: 0 0 auto;
		width: 16px;
		height: 16px;
	}

	.toggle-input input {
		appearance: none;
		-webkit-appearance: none;
		position: absolute;
		inset: 0;
		width: 16px;
		height: 16px;
		margin: 0;
		border-radius: 4px;
		border: 1.5px solid var(--border-strong);
		background: var(--surface-solid);
		cursor: pointer;
		transition:
			background 0.15s,
			border-color 0.15s;
	}

	.toggle-input input:checked {
		background: var(--accent);
		border-color: var(--accent);
	}

	.toggle-input input:disabled {
		cursor: default;
	}

	.toggle-input input:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.toggle-input :global(svg) {
		position: relative;
		z-index: 1;
		width: 11px;
		height: 11px;
		stroke-width: 3;
		color: var(--text-inverse);
		pointer-events: none;
		opacity: 0;
		transition: opacity 0.15s;
	}

	.toggle-input input:checked + :global(svg) {
		opacity: 1;
	}
</style>
