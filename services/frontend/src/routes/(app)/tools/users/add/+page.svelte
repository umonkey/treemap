<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import Button from '$lib/ui/button/Button.svelte';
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
			<Button type="submit" disabled={pageState.inviting}>
				{pageState.inviting ? locale.inviting() : locale.inviteSubmit()}
			</Button>
			<Button type="secondary" link="/tools/users">Cancel</Button>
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

	@media screen and (max-width: 767px) {
		.users-page {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
