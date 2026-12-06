<script lang="ts">
	import Overlay from '$lib/components/layout/Overlay.svelte';
	import SidebarSearchInput from '$lib/components/search/SidebarSearchInput.svelte';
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
		narrow = false
	} = $props<{
		title: string;
		children: Snippet;
		nopadding?: boolean;
		buttons?: ButtonDef[];
		header?: Snippet;
		onCancel?: () => void;
		variant?: 'standard' | 'bottom';
		narrow?: boolean;
	}>();

	const state = new DialogState();

	$effect(() => {
		return state.init(!narrow);
	});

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

<Overlay onClick={close} backdrop="none">
	<form class="dialog" class:variant-bottom={variant === 'bottom'} class:narrow>
		{#if header}
			{@render header()}
		{:else}
			<div class="search">
				<SidebarSearchInput
					value={state.query}
					onInput={state.handleInput}
					onSearch={state.handleSearch}
					onClose={close}
				/>
			</div>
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

		width: 600px;
		max-width: 600px;
		margin-left: calc((100vw - 600px) / 2);

		top: 50%;
		transform: translateY(-50%);

		background-color: var(--color-surface-1);
		border-radius: var(--radius-lg);
		overflow: hidden;
		box-shadow: var(--shadow-lg);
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

		background-color: var(--color-surface-3);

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
		font-size: 120%;
		font-weight: 400;
		line-height: 30px;
		text-align: left;
		margin: 0;
		flex: 1 0 auto;

		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.search {
		display: none;
	}

	.body {
		margin: 0 auto;
		padding: var(--space-sm);
		width: 100%;
		box-sizing: border-box;

		min-height: 40vh;
		max-height: 80vh;
		overflow-x: hidden;
		overflow-y: scroll;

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

	@media screen and (max-width: 600px) {
		.dialog {
			margin-left: 0;
		}
	}

	/** Make the dialog full-screen on mobile devices. **/
	@media screen and (max-width: 1023px) {
		.dialog {
			width: 100vw;
			height: auto;
			max-height: 80dvh;
			border-radius: var(--radius-lg) var(--radius-lg) 0 0;

			transform: none;
			top: auto;
			left: 0;
			bottom: 0;

			&.variant-bottom {
				top: auto;
				bottom: 0;
				height: auto;
				max-height: 80dvh;
				border-top-left-radius: var(--radius-lg);
				border-top-right-radius: var(--radius-lg);
				background-color: var(--color-surface-1);
				box-shadow: var(--shadow-lg);

				.title {
					background-color: transparent;
					border-bottom: none;
					padding: 0 var(--space-sm);
					height: auto;
					min-height: 40px;

					.button {
						flex-basis: 30px;
						height: 30px;

						button {
							width: 30px;
							height: 30px;
						}
					}

					h2 {
						text-align: left;
						font-size: 120%;
						line-height: 30px;
						flex-shrink: 1;
						white-space: nowrap;
						overflow: hidden;
						text-overflow: ellipsis;
					}
				}

				.body {
					height: auto;
					max-height: none;
					min-height: auto;
					padding-bottom: calc(var(--space-md) + env(safe-area-inset-bottom));
				}

				animation: slideUp 0.2s ease-out;
			}
		}

		.title {
			background-color: var(--color-surface-1);
		}

		.body {
			min-height: auto;
			max-height: none;
			flex: 1;
			padding-bottom: calc(var(--space-md) + env(safe-area-inset-bottom));
		}
	}

	/** Dock the dialog to the left on desktop, full height, overlaying the sidebar. **/
	@media screen and (min-width: 1024px) {
		.dialog {
			top: 0;
			left: 0;
			transform: none;
			margin-left: 0;
			width: 50vw;
			max-width: 700px;
			height: 100%;
			border-radius: 0;
			box-shadow: none;

			&.narrow {
				width: var(--sidebar-width-desktop);
				max-width: var(--sidebar-width-desktop);
			}
		}

		.search {
			display: block;
			padding: var(--space-sm);
			box-sizing: border-box;
		}

		.title {
			background-color: transparent;

			.button {
				display: none;
			}
		}

		.body {
			flex: 1;
			min-height: 0;
			max-height: none;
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
