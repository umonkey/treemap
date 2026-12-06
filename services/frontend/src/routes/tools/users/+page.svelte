<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import PageHeader from '$lib/ui/header/PageHeader.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		pageState.reload();
	});
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

<article>
	<PageHeader text={locale.title()} />

	<section class="invite-section">
		<h2>{locale.inviteHeading()}</h2>
		<Form onSubmit={pageState.invite}>
			<TextInput
				label={locale.emailLabel()}
				type="email"
				placeholder={locale.emailPlaceholder()}
				value={pageState.inviteEmail}
				onChange={(value) => (pageState.inviteEmail = value)}
				disabled={pageState.inviting}
			/>

			<TextInput
				label={locale.nameLabel()}
				placeholder={locale.namePlaceholder()}
				value={pageState.inviteName}
				onChange={(value) => (pageState.inviteName = value)}
				disabled={pageState.inviting}
			/>

			<FormElement label={locale.roleLabel()}>
				<select bind:value={pageState.inviteRole} disabled={pageState.inviting}>
					<option value="viewer">{locale.roleViewer()}</option>
					<option value="user">{locale.roleUser()}</option>
					<option value="editor">{locale.roleEditor()}</option>
					<option value="admin">{locale.roleAdmin()}</option>
				</select>
			</FormElement>

			<Buttons>
				<Button type="submit" disabled={pageState.inviting}>
					{pageState.inviting ? locale.inviting() : locale.inviteSubmit()}
				</Button>
			</Buttons>
		</Form>
	</section>

	{#if pageState.loading}
		<p>{locale.loading()}</p>
	{:else if pageState.error}
		<p class="error">{locale.errorLoading(pageState.error.description)}</p>
	{:else}
		<div class="user-list">
			<table>
				<thead>
					<tr>
						<th></th>
						<th>{locale.nameColumn()}</th>
						<th>{locale.rolesColumn()}</th>
					</tr>
				</thead>
				<tbody>
					{#each pageState.users as user (user.user.id)}
						<tr>
							<td>
								{#if user.user.picture}
									<img
										src={user.user.picture}
										alt=""
										referrerpolicy="no-referrer"
										class="user-pic"
									/>
								{/if}
							</td>
							<td width="100%">
								<a href="/tools/users/{user.user.id}">{user.user.name}</a>
							</td>
							<td>
								<div class="roles">
									{#each user.roles || [] as role}
										<span class="role">{role}</span>
									{/each}
								</div>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
</article>

<style>
	.invite-section {
		margin-bottom: var(--space-lg);
		padding-bottom: var(--space-md);
		border-bottom: 1px solid var(--color-sep);
	}

	.invite-section select {
		width: 100%;
		padding: var(--space-sm);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		background-color: transparent;
		color: var(--color-text);
		box-sizing: border-box;
	}

	.error {
		color: var(--color-danger);
	}

	.user-list table {
		width: 100%;
		border-collapse: collapse;
	}

	.user-list th,
	.user-list td {
		padding: var(--space-sm);
		border-bottom: 1px solid var(--color-sep);
		text-align: left;
	}

	.user-pic {
		width: 32px;
		height: 32px;
		border-radius: 50%;
		object-position: center;
		object-fit: cover;
		overflow: hidden;
	}

	.roles {
		display: flex;
		gap: var(--space-xs);
	}

	.role {
		background-color: var(--color-surface-2);
		padding: var(--space-2xs) var(--space-sm);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		white-space: nowrap;
		color: var(--color-text);
	}
</style>
