<script lang="ts">
	const {
		value,
		label,
		active = false,
		onClick
	} = $props<{
		value: string;
		label: string;
		active?: boolean;
		onClick: (value: string) => void;
	}>();

	const handleClick = (e: Event) => {
		e.preventDefault();
		onClick(value);
	};
</script>

<button class:active={!!active} onclick={handleClick} type="button">{label}</button>

<style>
	button {
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		padding: var(--space-sm) var(--space-md);
		margin: 0;
		cursor: pointer;
		background-color: var(--color-secondary);
		color: var(--color-secondary-fg);

		&:hover {
			background-color: var(--color-secondary-hover);
		}

		&.active {
			background-color: var(--color-primary);
			border-color: var(--color-primary);
			color: var(--color-primary-fg);
		}

		&:focus-visible {
			outline: 2px solid var(--color-border-focus);
			outline-offset: 2px;
		}
	}
</style>
