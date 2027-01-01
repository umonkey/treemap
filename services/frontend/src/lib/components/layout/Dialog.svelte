<script lang="ts">
	import Overlay from '$lib/components/layout/Overlay.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import type { Snippet } from 'svelte';
	import { DialogState } from './Dialog.svelte.ts';

	type ButtonDef = {
		title: string;
		onClick: () => void;
		disabled?: boolean;
	};

	const {
		title,
		children,
		buttons,
		header,
		nopadding,
		onCancel,
		variant = 'standard',
		blocking = true
	} = $props<{
		title: string;
		children: Snippet;
		nopadding?: boolean;
		buttons?: ButtonDef[];
		header?: Snippet;
		onCancel?: () => void;
		variant?: 'standard' | 'bottom';
		blocking?: boolean;
	}>();

	const state = new DialogState();

	const close = () => {
		if (onCancel) {
			onCancel();
		} else {
			state.handleClose();
		}
	};
</script>

<svelte:head>
	<title>{title}</title>
</svelte:head>

<Overlay onClick={blocking ? close : undefined} backdrop="none" {blocking}>
	<form class="dialog" class:variant-bottom={variant === 'bottom'} class:nonblocking={!blocking}>
		{#if header}
			{@render header()}
		{:else}
			<div class="title">
				<h2>{title}</h2>
				<div class="button">
					<button type="button" onclick={close}>
						<CloseIcon />
					</button>
				</div>
			</div>
		{/if}

		<div class="body" class:nopadding={!!nopadding} class:nobuttons={!buttons}>
			{@render children()}
		</div>

		{#if buttons}
			<div class="actions">
				{#each buttons as button}
					<Button type="button" onClick={button.onClick} disabled={button.disabled}
						>{button.title}</Button
					>
				{/each}
			</div>
		{/if}
	</form>
</Overlay>

<style>
	.dialog {
		position: absolute;
		display: flex;
		flex-direction: column;

		left: 50%;
		top: 50%;
		transform: translate(-50%, -50%);

		width: min(600px, calc(100vw - 32px));
		max-width: 600px;
		max-height: 85dvh;

		background-color: var(--surface-solid);
		border-radius: var(--radius-control);
		overflow: hidden;
		box-shadow: var(--shadow-lg);

		&.nonblocking {
			pointer-events: auto;
		}
	}

	.button {
		flex: 0 0 auto;
		min-width: 30px;
		display: block;
		height: 30px;

		:global(svg) {
			width: 22px;
			height: 22px;
		}
	}

	.title,
	.actions {
		width: 100%;
		padding: var(--space-sm) var(--space-md);
		box-sizing: border-box;

		background-color: var(--surface-muted);

		display: flex;
		flex-direction: row;
		align-items: center;
		gap: var(--space-md);
	}

	.title {
		padding: var(--space-sm);
	}

	.actions {
		height: var(--dialog-footer-size);
	}

	h2 {
		font-size: var(--text-md);
		font-weight: 700;
		line-height: 30px;
		text-align: left;
		margin: 0;
		flex: 1 0 auto;

		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.body {
		font-weight: 400;
		margin: 0 auto;
		padding: var(--space-md);
		width: 100%;
		box-sizing: border-box;

		min-height: 0;
		overflow-x: hidden;
		overflow-y: auto;

		display: flex;
		flex-direction: column;
		gap: var(--space-md);
		align-items: stretch;

		&.nopadding {
			padding: var(--space-md) 0;
		}
	}

	button {
		background-color: transparent;
		border: none;
		border-radius: var(--radius-sm);
		color: var(--color-text);
		height: 30px;
		width: 30px;
		cursor: pointer;
		opacity: 0.5;

		&:focus-visible {
			outline: 2px solid var(--color-border-focus);
			opacity: 1;
		}
	}

	@media screen and (max-width: 1023px) {
		.dialog {
			left: 0;
			top: auto;
			bottom: 0;
			transform: none;
			width: 100vw;
			height: auto;
			max-height: 88dvh;
			border-radius: var(--radius-control) var(--radius-control) 0 0;
			animation: slideUp 0.2s ease-out;
		}

		.body {
			max-height: none;
			flex: 1;
			padding-bottom: calc(var(--space-md) + env(safe-area-inset-bottom));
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
