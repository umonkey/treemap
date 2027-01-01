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
		nowrap = false
	}: {
		children: Snippet;
		type?:
			'submit' | 'button' | 'reset' | 'cancel' | 'secondary' | 'tertiary' | 'outline' | 'danger';
		onClick?: (e: MouseEvent) => void;
		link?: string;
		disabled?: boolean;
		square?: boolean;
		nowrap?: boolean;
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
	<a href={link} class={className} target={getTarget()} class:square={!!square}>
		{@render children()}
	</a>
{:else}
	<button
		type={type == 'submit' ? 'submit' : 'button'}
		disabled={!!disabled}
		class={className}
		onclick={onClick}
		class:square={!!square}
		class:nowrap={!!nowrap}>{@render children()}</button
	>
{/if}

<style>
	.button {
		background-color: var(--color-primary);
		border: none;
		color: var(--color-primary-fg);
		outline: none;
		cursor: pointer;
		border-radius: var(--radius-md);
		text-decoration: none;
		font-family: inherit;
		box-sizing: border-box;
		display: inline-block;

		font-size: var(--text-sm);
		font-weight: 600;
		line-height: 1.25rem;
		padding: var(--space-xs) var(--space-md);

		/* SVG icons sometimes expand the button. */
		height: 2.125rem;

		&:hover:not(:disabled) {
			background-color: var(--color-primary-hover);
		}

		&:focus-visible {
			outline: 2px solid var(--color-border-focus);
			outline-offset: 2px;
		}

		&.cancel,
		&.secondary {
			background-color: var(--color-secondary);
			color: var(--color-secondary-fg);

			&:hover:not(:disabled) {
				background-color: var(--color-secondary-hover);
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
			background-color: var(--color-secondary);
			color: var(--color-secondary-fg);
			text-decoration: underline;

			&:hover:not(:disabled) {
				background-color: var(--color-secondary-hover);
			}
		}

		&.outline {
			background-color: transparent;
			border: 1px solid var(--color-primary);
			color: var(--color-primary);

			&:hover:not(:disabled) {
				background-color: var(--color-primary);
				color: var(--color-primary-fg);
			}
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}

		&.square {
			aspect-ratio: 1 / 1;
			flex-shrink: 0;
			width: 2.125rem;
			height: 2.125rem;
			padding: var(--space-sm);
			display: flex;
			align-items: center;
			justify-content: center;
			overflow: hidden;
		}
	}

	.nowrap {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
</style>
