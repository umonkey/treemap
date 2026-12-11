<script lang="ts">
	import PaperPlaneIcon from '$lib/icons/PaperPlaneIcon.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import type { CommentEntityType } from '$lib/types';
	import Form from '$lib/ui/form/Form.svelte';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import { CommentFormLogic } from './CommentForm.svelte.ts';
	import { locale as commentsLocale } from './comments.lang';

	const {
		entityType,
		entityId,
		onSubmitted
	}: {
		entityType: CommentEntityType;
		entityId: string;
		onSubmitted?: () => void;
	} = $props();

	const formState = new CommentFormLogic();
	const canWrite = $derived(authStore.hasPermission('comment:create'));

	const handleSubmit = async () => {
		if (!canWrite) {
			return;
		}

		if (await formState.submit(entityType, entityId)) {
			onSubmitted?.();
		}
	};

	const handleInput = (event: Event & { currentTarget: HTMLInputElement }) => {
		formState.handleChange(event.currentTarget.value);
	};
</script>

{#if authStore.isAuthenticated}
	<Form onSubmit={handleSubmit}>
		<div class="input-row">
			<input
				type="text"
				placeholder={commentsLocale.placeholder()}
				value={formState.message}
				oninput={handleInput}
				disabled={!canWrite || formState.submitting}
			/>

			<button
				type="submit"
				class="send-button"
				aria-label={commentsLocale.send()}
				title={commentsLocale.send()}
				disabled={!canWrite || !formState.message || formState.submitting}
			>
				<span class="icon">
					<PaperPlaneIcon />
				</span>
			</button>
		</div>

		{#if !canWrite}
			<p>{appLocale.commentNoPermission()}</p>
		{/if}
	</Form>
{:else}
	<p>{appLocale.commentSignIn()}</p>
	<SignInButton />
{/if}

<style>
	.input-row {
		display: flex;
		align-items: stretch;
		gap: var(--space-sm);
	}

	input {
		flex: 1;
		min-width: 0;
		margin: 0;
		padding: 0 var(--space-sm);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		background-color: var(--input-bg);
		color: var(--color-text);
		outline: none;

		&:focus {
			border-color: var(--color-border-focus);
			outline: none;
		}
	}

	.send-button {
		flex-shrink: 0;
		width: auto;
		margin: 0;
		padding: var(--space-sm) var(--space-md);
		border: none;
		border-radius: var(--radius-md);
		background-color: var(--color-primary);
		color: var(--color-primary-fg);
		cursor: pointer;
		display: flex;
		align-items: center;
		justify-content: center;

		&:hover:not(:disabled) {
			background-color: var(--color-primary-hover);
		}

		&:disabled {
			opacity: 0.5;
			cursor: default;
		}
	}

	.icon {
		width: 1.25rem;
		height: 1.25rem;
		display: flex;
		align-items: center;
		justify-content: center;
	}
</style>
