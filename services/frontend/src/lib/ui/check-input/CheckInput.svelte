<script lang="ts">
	let {
		value = $bindable(false),
		label = '',
		hint = '',
		disabled = false,
		id,
		onChange
	} = $props<{
		value: boolean;
		label?: string;
		hint?: string;
		disabled?: boolean;
		id?: string;
		onChange?: (value: boolean) => void;
	}>();

	const handleChange = (e: Event) => {
		const target = e.target as HTMLInputElement;
		if (onChange) {
			onChange(target.checked);
		}
	};
</script>

{#if label || hint}
	<label class:disabled>
		<div class="switch">
			<input type="checkbox" {id} bind:checked={value} {disabled} onchange={handleChange} />
			<span class="slider"></span>
		</div>
		<span>{label}</span>
	</label>
{:else}
	<label class="standalone" class:disabled>
		<div class="switch">
			<input type="checkbox" {id} bind:checked={value} {disabled} onchange={handleChange} />
			<span class="slider"></span>
		</div>
	</label>
{/if}

<style>
	label {
		display: flex;
		flex-direction: row;
		gap: var(--space-md);
		align-items: center;
		cursor: pointer;
	}

	.switch {
		position: relative;
		display: inline-block;
		width: 44px;
		height: 24px;
		vertical-align: middle;
	}

	.switch input {
		opacity: 0;
		width: 0;
		height: 0;
	}

	.slider {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		background-color: var(--color-surface-3);
		transition: 0.3s;
		border-radius: var(--radius-round);
	}

	.slider:before {
		position: absolute;
		content: '';
		height: 20px;
		width: 20px;
		left: 2px;
		bottom: 2px;
		background-color: var(--color-primary-fg);
		transition: 0.3s;
		border-radius: 50%;
		box-shadow: var(--shadow-sm);
	}

	input:checked + .slider {
		background-color: var(--color-primary);
	}

	input:focus + .slider {
		box-shadow: 0 0 0 2px var(--color-border-focus);
	}

	input:checked + .slider:before {
		transform: translateX(20px);
	}

	.disabled {
		opacity: 0.6;
		pointer-events: none;
	}

	.standalone {
		display: block;
	}
</style>
