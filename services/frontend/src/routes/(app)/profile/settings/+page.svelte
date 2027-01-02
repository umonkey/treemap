<script lang="ts">
	import { untrack } from 'svelte';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import FileUploader from '$lib/ui/file-uploader/FileUploader.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import DisplayNameInput from './DisplayNameInput.svelte';
	import LanguageInput from './LanguageInput.svelte';
	import WakeLockInput from './WakeLockInput.svelte';
	import { SettingsPage } from './page.svelte.ts';

	const pageState = new SettingsPage();

	$effect(() => {
		untrack(() => pageState.reload());
	});
</script>

<div class="profile-settings">
	<AuthWrapper>
		{#if pageState.loading}
			<div class="settings-state" aria-busy="true">Loading…</div>
		{:else if pageState.error}
			<div class="settings-state error" role="alert">{pageState.error}</div>
		{:else if pageState.data}
			<Form>
				<DisplayNameInput bind:value={pageState.name} onSave={pageState.handleNameBlur} />

				<WakeLockInput />

				<LanguageInput />

				<FileUploader
					label="Update profile picture:"
					onBusy={pageState.handleFileBusy}
					onChange={pageState.handleFileChange}
					single
				/>
			</Form>
		{/if}
	</AuthWrapper>
</div>

<style>
	.profile-settings {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.profile-settings :global(form) {
		gap: 12px;
	}

	.profile-settings :global(.form-element) {
		gap: 5px;
	}

	.profile-settings :global(.form-element > label > span) {
		margin-bottom: 0;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
	}

	.profile-settings :global(.form-element input),
	.profile-settings :global(.form-element textarea) {
		height: 36px;
		padding: 0 10px;
		box-sizing: border-box;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		outline: none;
	}

	.profile-settings :global(.form-element input:focus),
	.profile-settings :global(.form-element textarea:focus) {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.profile-settings :global(.dropdown-select .trigger) {
		min-height: 36px;
		padding: 0 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-sm);
	}

	.profile-settings :global(.dropdown-select .trigger:focus-visible) {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.profile-settings :global(.dropdown-select .options) {
		border-color: var(--border-strong);
		background: var(--surface-solid);
	}

	.profile-settings :global(.dropdown-select .option:hover),
	.profile-settings :global(.dropdown-select .option.selected) {
		background: var(--surface-hover);
	}

	.profile-settings :global(.uploader > .label) {
		margin: 0 0 5px;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
		opacity: 1;
	}

	.profile-settings :global(.uploader label) {
		border-radius: var(--radius-control);
		background: var(--surface-muted);
		color: var(--text-secondary);
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.profile-settings :global(.uploader label:hover) {
		background: var(--surface-hover);
		color: var(--text-primary);
	}

	.profile-settings :global(.uploader label:focus-within) {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.profile-settings :global(.uploader) {
		height: 64px;
	}

	.profile-settings :global(.uploader label) {
		height: 64px;
	}

	.profile-settings :global(.switch .slider) {
		background: var(--surface-active);
	}

	.profile-settings :global(.switch input:checked + .slider) {
		background: var(--accent);
	}

	.settings-state {
		padding: 28px 0;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.settings-state.error {
		color: var(--color-danger);
	}
</style>
