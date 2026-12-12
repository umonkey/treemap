<script lang="ts">
	import { page } from '$app/state';
	import PageHeader from '$lib/ui/header/PageHeader.svelte';
	import { untrack } from 'svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();
	const id = $derived(page.params.id as string);

	$effect(() => {
		if (id) {
			untrack(() => pageState.reload(id));
		}
	});

	const user = $derived(pageState.user);
</script>

<svelte:head>
	{#if user}
		<title>User Properties: {user.name}</title>
	{/if}
</svelte:head>

<article>
	{#if pageState.loading}
		<p>Loading...</p>
	{:else if pageState.error}
		<p class="error">Error loading user: {pageState.error.description}</p>
	{:else if user}
		<PageHeader
			text="User Properties"
			button={{ label: 'Edit', link: `/tools/users/${user.id}/edit` }}
		/>
		<div class="user-details">
			<h2>{user.name}</h2>
			{#if user.picture}
				<img src={user.picture} alt={user.name} class="user-pic-large" />
			{/if}

			<dl>
				<dt>ID</dt>
				<dd>{user.id}</dd>

				<dt>Email</dt>
				<dd>{user.email}</dd>

				<dt>Trees Count</dt>
				<dd>{user.trees_count}</dd>

				<dt>Comments Count</dt>
				<dd>{user.comments_count}</dd>

				<dt>Files Count</dt>
				<dd>{user.files_count}</dd>

				<dt>Roles</dt>
				<dd>{(user.roles || []).join(', ')}</dd>

				<dt>Permissions</dt>
				<dd>
					<ul>
						{#each user.permissions || [] as perm}
							<li><code>{perm}</code></li>
						{/each}
					</ul>
				</dd>
			</dl>
		</div>
	{/if}
</article>

<style>
	.user-details dl {
		display: grid;
		grid-template-columns: max-content auto;
		gap: var(--space-sm) var(--size-4);
	}

	.user-pic-large {
		max-width: 200px;
		border-radius: var(--radius-md);
		margin-bottom: var(--space-md);
	}
</style>
