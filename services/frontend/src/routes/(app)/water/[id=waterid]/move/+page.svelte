<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/stores';
	import { locale } from '$lib/locale';
	import { PageState } from './page.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import TagIcon from '$lib/icons/TagIcon.svelte';
	import Ruler from '$lib/icons/Ruler.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import { mapBottomPadding } from '$lib/components/map/mapBottomPadding';
	import '$lib/styles/variables.css';

	const pageState = new PageState();

	const id = $derived($page.params.id as string);

	onMount(() => {
		pageState.init(id);
		return pageState.destroy;
	});
</script>

<svelte:head>
	<title>{locale.waterMoveTitle()} — {locale.appTitle()}</title>
</svelte:head>

<div class="panel" use:mapBottomPadding>
	{#if pageState.source}
		<div class="header">
			<div class="title">
				{locale.waterMoveTitle()}
			</div>
			<button
				class="close"
				aria-label={locale.editCancel()}
				onclick={() => pageState.handleCancel(id)}><CloseIcon /></button
			>
		</div>

		<div class="props">
			<div class="line">
				<div class="icon">
					<TagIcon />
				</div>
				<div class="value">{locale.waterStatus(pageState.source.status)}</div>
			</div>
			<div class="line">
				<div class="icon">
					<Ruler />
				</div>
				<div class="value">
					{locale.distanceLabel(locale.meters(pageState.distance.toFixed(1)))}
				</div>
			</div>
		</div>

		{#if pageState.error}
			<p class="error">{pageState.error}</p>
		{/if}

		<Buttons>
			<Button onClick={() => pageState.handleConfirm(id)} disabled={pageState.busy} nowrap
				>{locale.confirm()}</Button
			>
			<Button type="secondary" onClick={() => pageState.handleCancel(id)} nowrap
				>{locale.editCancel()}</Button
			>
		</Buttons>
	{/if}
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
		border-top-left-radius: var(--radius-lg);
		border-top-right-radius: var(--radius-lg);
		border-right: 1px solid var(--color-border);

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

		.error {
			color: var(--color-danger);
			margin: 0;
			font-size: var(--text-sm);
		}
	}

	/* Desktop */
	@media (min-width: 1024px) {
		.panel {
			top: 0;
			left: 0;
			width: var(--sidebar-width-desktop);
			height: 100vh;
			border-radius: 0px;
			border-right: 1px solid var(--color-sep);

			.header {
				margin-bottom: var(--space-sm);
			}
		}
	}

	/* Mobile */
	@media screen and (max-width: 1023px) {
		.panel {
			bottom: var(--bottom-nav-height);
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
