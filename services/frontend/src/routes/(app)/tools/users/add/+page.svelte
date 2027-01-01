<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import Form from '$lib/ui/form/Form.svelte';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import { locale } from '../lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();
</script>

<svelte:head>
	<title>{locale.inviteHeading()} — {appLocale.appTitle()}</title>
</svelte:head>

<div class="users-page">
	<Form onSubmit={pageState.invite}>
		<TextInput
			label={locale.emailLabel()}
			type="email"
			placeholder={locale.emailPlaceholder()}
			value={pageState.email}
			onChange={(value) => (pageState.email = value)}
			disabled={pageState.inviting}
		/>

		<TextInput
			label={locale.nameLabel()}
			placeholder={locale.namePlaceholder()}
			value={pageState.name}
			onChange={(value) => (pageState.name = value)}
			disabled={pageState.inviting}
		/>

		<FormElement label={locale.roleLabel()}>
			<select class="users-select" bind:value={pageState.role} disabled={pageState.inviting}>
				<option value="viewer">{locale.roleViewer()}</option>
				<option value="user">{locale.roleUser()}</option>
				<option value="editor">{locale.roleEditor()}</option>
				<option value="admin">{locale.roleAdmin()}</option>
			</select>
		</FormElement>

		<div class="actions">
			<button class="users-btn primary" type="submit" disabled={pageState.inviting}>
				{pageState.inviting ? locale.inviting() : locale.inviteSubmit()}
			</button>
			<a class="users-btn" href="/tools/users">Cancel</a>
		</div>
	</Form>
</div>

<style>
	.users-page {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
	}

	.users-select {
		width: 100%;
		height: 36px;
		padding: 0 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		outline: none;
		box-sizing: border-box;
	}

	.users-select:focus {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.users-btn {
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
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.users-btn:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.users-btn.primary {
		border-color: transparent;
		background: var(--accent);
		color: var(--text-inverse);
	}

	.users-btn.primary:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.users-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.users-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media screen and (max-width: 767px) {
		.users-page {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
