<script lang="ts">
	import { page } from '$app/state';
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

<div class="user-page">
	{#if pageState.loading}
		<div class="user-state" aria-busy="true">Loading user…</div>
	{:else if pageState.error}
		<div class="user-state error" role="alert">
			Error loading user: {pageState.error.description}
		</div>
	{:else if user}
		<div class="user-head">
			<div class="user-identity">
				{#if user.picture}
					<img src={user.picture} alt="" class="user-pic" referrerpolicy="no-referrer" />
				{:else}
					<span class="user-pic placeholder" aria-hidden="true"
						>{user.name.slice(0, 1).toUpperCase()}</span
					>
				{/if}
				<h2>{user.name}</h2>
			</div>
			<a class="user-btn" href={`/tools/users/${user.id}/edit`}>Edit</a>
		</div>

		<dl>
			<dt>ID</dt>
			<dd>{user.id}</dd>

			<dt>Email</dt>
			<dd>{user.email}</dd>

			<dt>Trees</dt>
			<dd>{user.trees_count}</dd>

			<dt>Comments</dt>
			<dd>{user.comments_count}</dd>

			<dt>Files</dt>
			<dd>{user.files_count}</dd>

			<dt>Roles</dt>
			<dd>
				<div class="roles">
					{#each user.roles || [] as role}
						<span class="role">{role}</span>
					{:else}
						—
					{/each}
				</div>
			</dd>

			<dt>Permissions</dt>
			<dd>
				{#if user.permissions?.length}
					<div class="permissions">
						{#each user.permissions as perm}
							<code>{perm}</code>
						{/each}
					</div>
				{:else}
					—
				{/if}
			</dd>
		</dl>

		<div class="actions">
			<a class="user-btn" href="/tools/users">Back to list</a>
		</div>
	{/if}
</div>

<style>
	.user-page {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.user-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.user-identity {
		display: flex;
		align-items: center;
		gap: 12px;
		min-width: 0;
	}

	.user-identity h2 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 700;
		color: var(--text-primary);
		overflow-wrap: anywhere;
	}

	.user-pic {
		flex: 0 0 auto;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		border-radius: 50%;
		object-position: center;
		object-fit: cover;
		overflow: hidden;
	}

	.user-pic.placeholder {
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 18px;
		font-weight: 700;
	}

	dl {
		margin: 0;
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		gap: 10px 18px;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	dt {
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		padding-top: 1px;
	}

	dd {
		margin: 0;
		color: var(--text-primary);
		overflow-wrap: anywhere;
	}

	.roles {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.role {
		display: inline-flex;
		align-items: center;
		padding: 2px 8px;
		border-radius: var(--radius-full);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 600;
		white-space: nowrap;
	}

	.permissions {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	code {
		padding: 2px 6px;
		border-radius: var(--radius-sm);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 11px;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		padding-top: 4px;
	}

	.user-btn {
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
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.user-btn:hover {
		background: var(--surface-hover);
	}

	.user-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.user-state {
		padding: 28px 0;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.user-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.user-page {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
