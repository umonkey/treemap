<script lang="ts">
	import { locale } from '$lib/locale';
	import { PageState } from './page.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import LocationIcon from '$lib/icons/LocationIcon.svelte';
	import Ruler from '$lib/icons/Ruler.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import { mapState } from '$lib/components/map/MapLibre.svelte.ts';
	import { componentState } from '$lib/components/map/NearestTree.svelte.ts';
	import { formatMeters } from '$lib/utils/trees';
	import { mapMode } from '$lib/stores/mapMode.svelte';
	import CloseOnEscape from '$lib/components/layout/CloseOnEscape.svelte';
	import { mapBottomPadding } from '$lib/components/map/mapBottomPadding';
	import { onMount } from 'svelte';
	import '$lib/styles/variables.css';

	const pageState = new PageState();

	onMount(() => {
		mapMode.set('add');
		return () => {
			mapMode.set(undefined);
		};
	});
</script>

<svelte:head>
	<title>{locale.addTitle()} — {locale.appTitle()}</title>
</svelte:head>

<CloseOnEscape onClose={pageState.handleCancel} />

<div class="panel" use:mapBottomPadding>
	<div class="header">
		<div class="title">
			{locale.addTitle()}
		</div>
		<button class="close" aria-label={locale.editCancel()} onclick={pageState.handleCancel}
			><CloseIcon /></button
		>
	</div>

	<div class="props">
		<div class="line">
			<div class="icon">
				<LocationIcon />
			</div>
			<div class="value">
				{mapState.center.lat.toFixed(6)}, {mapState.center.lng.toFixed(6)}
			</div>
		</div>

		{#if componentState.nearest}
			<div class="line">
				<div class="icon">
					<Ruler />
				</div>
				<div class="value">
					{locale.distanceLabel(formatMeters(componentState.nearest.distance))}
				</div>
			</div>
		{/if}
	</div>

	<Buttons>
		<Button onClick={pageState.handleConfirm} disabled={pageState.saving} nowrap>
			{locale.addButton()}
		</Button>
		<Button type="secondary" onClick={pageState.handleQuickAdd} disabled={pageState.saving} nowrap>
			{locale.addQuickAddButton()}
		</Button>
	</Buttons>
</div>

<style>
	.panel {
		z-index: 2;

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);

		padding: var(--space-sm);
		line-height: 1.5em;

		position: fixed;
		bottom: 0px;

		width: 100%;
		min-height: 132px;
		box-sizing: border-box;
		background-color: var(--color-surface-1);
		border-top-left-radius: var(--radius-control);
		border-top-right-radius: var(--radius-control);
		border: 0;
		box-shadow: var(--shadow-lg);

		.header {
			display: flex;
			flex-direction: row;

			.close {
				flex-basis: 30px;
				flex-grow: 0;
				flex-shrink: 0;

				width: 30px;
				height: 30px;
				cursor: pointer;

				background-color: transparent;
				border: none;
				color: var(--color-text);
				opacity: 0.5;
			}
		}

		.title {
			flex-grow: 1;
			flex-shrink: 1;
			font-size: 120%;
			line-height: 30px;

			white-space: nowrap;
			overflow: hidden;
			text-overflow: ellipsis;
		}

		.props {
			opacity: 0.7;
			display: flex;
			flex-direction: column;
			gap: var(--space-xs);

			.line {
				white-space: nowrap;
				overflow: hidden;
				text-overflow: ellipsis;

				display: flex;
				flex-direction: row;
				align-items: center;
				gap: var(--space-sm);

				.icon {
					width: 20px;
					height: 20px;
				}
			}
		}
	}

	/* Desktop */
	@media (min-width: 1024px) {
		.panel {
			top: auto;
			bottom: calc(16px + env(safe-area-inset-bottom));
			left: 50%;
			transform: translateX(-50%);
			width: min(420px, calc(100vw - 32px));
			height: auto;
			border-radius: var(--radius-control);
			box-shadow: var(--shadow-lg);
			background-color: var(--surface);
			backdrop-filter: var(--blur-surface);
			-webkit-backdrop-filter: var(--blur-surface);
		}
	}

	/* Mobile */
	@media screen and (max-width: 1023px) {
		.panel {
			bottom: 0;
			border-width: 0;
			animation: slideUp 0.2s ease-out;
		}
	}

	@keyframes slideUp {
		from {
			transform: translateY(100%);
		}
		to {
			transform: translateY(0);
		}
	}
</style>
