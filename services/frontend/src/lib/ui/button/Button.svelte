<script lang="ts">
	import type { Snippet } from 'svelte';
	import '$lib/styles/colors.css';

	const {
		children,
		type = 'submit',
		onClick,
		link,
		disabled = false,
		square = false,
		nowrap = false,
		ariaLabel,
		title,
		download
	}: {
		children: Snippet;
		type?:
			'submit' | 'button' | 'reset' | 'cancel' | 'secondary' | 'tertiary' | 'outline' | 'danger';
		onClick?: (e: MouseEvent) => void;
		link?: string;
		disabled?: boolean;
		square?: boolean;
		nowrap?: boolean;
		ariaLabel?: string;
		title?: string;
		download?: boolean | string;
	} = $props();

	const className = $derived(`button ${type}`);

	const getTarget = () => {
		if (link?.startsWith('http')) {
			return '_blank';
		}

		return undefined;
	};
</script>

{#if link}
	<a
		href={link}
		class={className}
		target={getTarget()}
		onclick={onClick}
		aria-label={ariaLabel}
		{title}
		{download}
		class:square={!!square}
		class:nowrap={!!nowrap}>{@render children()}</a
	>
{:else}
	<button
		type={type == 'submit' ? 'submit' : 'button'}
		disabled={!!disabled}
		class={className}
		onclick={onClick}
		aria-label={ariaLabel}
		{title}
		class:square={!!square}
		class:nowrap={!!nowrap}>{@render children()}</button
	>
{/if}

<style>
	.button {
		background-color: var(--accent);
		border: 1px solid transparent;
		color: var(--text-inverse);
		outline: none;
		cursor: pointer;
		border-radius: var(--radius-control);
		text-decoration: none;
		font-family: inherit;
		box-sizing: border-box;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		text-align: center;

		font-size: var(--text-sm);
		font-weight: 600;
		line-height: 1.25rem;
		padding: 0 var(--space-4);

		/* SVG icons sometimes expand the button. */
		height: var(--control-size);

		&:hover:not(:disabled) {
			background-color: var(--accent-hover);
		}

		&:focus-visible {
			outline: 2px solid var(--accent);
			outline-offset: 2px;
		}

		&.cancel,
		&.secondary {
			background-color: var(--surface-solid);
			border-color: var(--border-strong);
			color: var(--text-primary);

			&:hover:not(:disabled) {
				background-color: var(--surface-hover);
			}
		}

		&.danger {
			background-color: var(--color-danger);
			color: var(--color-danger-fg);

			&:hover:not(:disabled) {
				background-color: var(--color-danger-hover);
			}
		}

		&.tertiary {
			background-color: var(--surface-solid);
			border-color: var(--border-strong);
			color: var(--text-primary);
			text-decoration: underline;

			&:hover:not(:disabled) {
				background-color: var(--surface-hover);
			}
		}

		&.outline {
			background-color: transparent;
			border: 1px solid var(--accent);
			color: var(--accent);

			&:hover:not(:disabled) {
				background-color: var(--accent);
				color: var(--text-inverse);
			}
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}

		&.square {
			aspect-ratio: 1 / 1;
			flex-shrink: 0;
			width: var(--control-size);
			height: var(--control-size);
			padding: var(--space-sm);
			overflow: hidden;
		}
	}

	.nowrap {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
</style>
