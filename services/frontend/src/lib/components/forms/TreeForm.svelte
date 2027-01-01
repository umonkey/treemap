<script lang="ts">
	import { locale } from '$lib/locale';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import type { Snippet } from 'svelte';

	type Props = {
		children?: Snippet;
		canSave?: boolean;
		saving?: boolean;
		onSubmit: () => void;
		onCancel: () => void;
		variant?: 'default' | 'metric';
	};

	const {
		children,
		canSave = true,
		saving = false,
		onSubmit,
		onCancel,
		variant = 'default'
	}: Props = $props();

	const handleSubmit = () => {
		if (!canSave || saving) {
			return;
		}

		onSubmit();
	};

	const handleCancel = () => {
		if (saving) {
			return;
		}

		onCancel();
	};
</script>

{#if variant === 'metric'}
	<Form onSubmit={handleSubmit}>
		<div class="metric-form">
			<AuthWrapper>
				{#if children}
					{@render children()}
				{/if}
			</AuthWrapper>
			<button type="submit" class="metric-save" disabled={!canSave || saving}>
				{locale.actionSave()}
			</button>
		</div>
	</Form>
{:else}
	<Form onSubmit={handleSubmit}>
		{#if children}
			<AuthWrapper>
				{@render children()}
			</AuthWrapper>
		{/if}

		<Buttons>
			<Button disabled={!canSave || saving}>{locale.editSave()}</Button>
			<Button type="cancel" onClick={handleCancel} disabled={saving}>{locale.editCancel()}</Button>
		</Buttons>
	</Form>
{/if}

<style>
	.metric-form {
		display: flex;
		flex-direction: row;
		align-items: flex-start;
		gap: 8px;
	}

	.metric-form :global(.form-element) {
		flex: 1 1 auto;
		min-width: 0;
	}

	.metric-form :global(.form-element label > span) {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		margin: -1px;
		overflow: hidden;
		clip: rect(0, 0, 0, 0);
		white-space: nowrap;
		border: 0;
	}

	.metric-form :global(.form-element .hint) {
		display: none;
	}

	.metric-form :global(input) {
		height: 36px;
		padding: 0 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-sm);
		font-variant-numeric: tabular-nums;
		line-height: 1.2;
	}

	.metric-form :global(input:focus),
	.metric-form :global(input:focus-visible) {
		border-color: var(--accent);
	}

	.metric-save {
		height: 36px;
		padding: 0 14px;
		border: 0;
		border-radius: var(--radius-control);
		background: var(--accent);
		color: var(--text-inverse);
		font-family: inherit;
		font-size: var(--text-xs);
		font-weight: 700;
		cursor: pointer;
		flex: 0 0 auto;
		transition: background 0.14s var(--ease-standard);
	}

	.metric-save:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.metric-save:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	@media (max-width: 767px) {
		.metric-form :global(input),
		.metric-save {
			height: 44px;
		}
	}
</style>
