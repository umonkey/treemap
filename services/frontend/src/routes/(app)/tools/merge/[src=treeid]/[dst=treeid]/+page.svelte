<script lang="ts">
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import CheckInput from '$lib/ui/check-input/CheckInput.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import { PageState } from './page.svelte.ts';

	const pageState = new PageState();

	const src = $derived(page.params.src as string);
	const dst = $derived(page.params.dst as string);

	$effect(() => {
		const nextSrc = src;
		const nextDst = dst;
		untrack(() => pageState.init(nextSrc, nextDst));
	});
</script>

<svelte:head>
	<title>Merge duplicate trees — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="merge-title">Merge duplicate trees</h2>
{/snippet}

<MapPanel
	onClose={() => goto(routes.toolsMerge())}
	modal
	modalWidth={520}
	modalHeight={480}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<AuthWrapper permission="tree:delete">
		<div class="merge-form-body">
			<p class="merge-form-intro">
				Merging marks the source tree as replaced and points it to the target tree. The target tree
				keeps its identity and receives the source tree's data.
			</p>

			<Form onSubmit={pageState.submit}>
				<TextInput
					label="Source tree id"
					type="number"
					value={pageState.src}
					onChange={pageState.setSrc}
				/>
				<TextInput
					label="Target tree id"
					type="number"
					value={pageState.dst}
					onChange={pageState.setDst}
				/>

				<CheckInput
					label="I understand that the source tree will be marked as replaced"
					bind:value={pageState.confirmed}
				/>

				{#if pageState.error}
					<p class="error" role="alert">{pageState.error.description}</p>
				{/if}

				<div class="actions">
					<button
						type="button"
						class="merge-btn"
						disabled={!pageState.canSwap}
						onclick={pageState.swap}>Swap</button
					>
					<button
						type="button"
						class="merge-btn danger"
						disabled={!pageState.canSubmit}
						onclick={pageState.submit}>Merge</button
					>
					<button type="button" class="merge-btn" onclick={pageState.cancel}>Cancel</button>
				</div>
			</Form>
		</div>
	</AuthWrapper>
</MapPanel>

<style>
	.merge-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.merge-form-body {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
	}

	.merge-form-intro {
		margin: 0 0 12px;
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.merge-form-body :global(form) {
		gap: 12px;
	}

	.merge-form-body :global(.form-element) {
		gap: 5px;
	}

	.merge-form-body :global(.form-element > label > span) {
		margin-bottom: 0;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
	}

	.merge-form-body :global(input) {
		box-sizing: border-box;
		height: 36px;
		padding: 0 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		outline: none;
	}

	.merge-form-body :global(input:focus) {
		border-color: var(--accent);
	}

	.error {
		margin: 0;
		color: var(--color-danger);
		font-size: var(--text-xs);
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		padding-top: 4px;
	}

	.merge-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 36px;
		padding: 0 14px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.merge-btn:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.merge-btn.danger {
		border-color: transparent;
		background: var(--color-danger);
		color: var(--color-danger-fg);
	}

	.merge-btn.danger:hover:not(:disabled) {
		background: var(--color-danger-hover);
	}

	.merge-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.merge-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media screen and (max-width: 767px) {
		.merge-form-body {
			padding: 14px 14px calc(16px + env(safe-area-inset-bottom));
		}

		.merge-form-body :global(input) {
			height: 44px;
		}

		.merge-btn {
			min-height: 44px;
			flex: 1 1 auto;
		}
	}
</style>
