<script lang="ts">
	import { locale } from '$lib/locale';
	import { PageState } from './page.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import { mapMode } from '$lib/stores/mapMode.svelte';
	import { onMount } from 'svelte';
	import RowSizeInput from '$lib/components/map/RowSizeInput.svelte';
	import { mapRowState } from '$lib/stores/mapRowState.svelte';
	import { mapStore } from '$lib/stores/mapStore.svelte';
	import CloseOnEscape from '$lib/components/layout/CloseOnEscape.svelte';
	import { mapBottomPadding } from '$lib/components/map/mapBottomPadding';
	import '$lib/styles/variables.css';

	const pageState = new PageState();

	onMount(() => {
		mapMode.set('add-row');
		mapRowState.init(mapStore.center);

		return () => {
			mapMode.set(undefined);
		};
	});

	$effect(() => {
		if (pageState.offset) {
			console.log(
				`Row offset: lat=${pageState.offset.lat.toFixed(6)} lon=${pageState.offset.lon.toFixed(6)}`
			);
		}
	});
</script>

<svelte:head>
	<title>{locale.addTitle()} — {locale.appTitle()}</title>
</svelte:head>

<CloseOnEscape onClose={pageState.handleCancel} />

<div class="panel" use:mapBottomPadding>
	<div class="header">
		<div class="title">
			{locale.addRowTitle()}
		</div>
		<button class="close" aria-label={locale.editCancel()} onclick={pageState.handleCancel}
			><CloseIcon /></button
		>
	</div>

	<div class="props">
		<div class="line">
			<Button type="secondary" onClick={pageState.setPointA} nowrap>
				{locale.addRowStartPoint()}
			</Button>

			<div class="value centered">
				{locale.meters(pageState.distance.toFixed(1))}
			</div>

			<Button type="secondary" onClick={pageState.setPointB} nowrap>
				{locale.addRowEndPoint()}
			</Button>
		</div>

		{#if mapRowState.pointA && mapRowState.pointB}
			<RowSizeInput
				value={mapRowState.count}
				distance={pageState.distance}
				onChange={pageState.handleCountChange}
			/>
		{/if}
	</div>

	<Buttons>
		<Button
			onClick={pageState.handleConfirm}
			disabled={pageState.saving || !mapRowState.pointA || !mapRowState.pointB}
			nowrap
		>
			{locale.addRowConfirmButton(mapRowState.count)}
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
			display: flex;
			flex-direction: column;
			gap: var(--space-sm);

			.line {
				display: flex;
				flex-direction: row;
				align-items: center;
				gap: var(--space-sm);

				.value {
					flex-grow: 1;
					font-size: var(--text-sm);
					opacity: 0.8;

					&.centered {
						text-align: center;
					}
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
