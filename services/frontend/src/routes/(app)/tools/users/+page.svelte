<script lang="ts">
	import { getContext, untrack } from 'svelte';
	import { PageState } from './page.svelte';
	import { locale } from './lang';
	import { USERS_CONTEXT_KEY, type UsersLayoutState } from './layout.svelte.ts';

	const pageState = new PageState();
	const layoutState = getContext<UsersLayoutState | undefined>(USERS_CONTEXT_KEY);

	$effect(() => {
		untrack(() => pageState.reload());
	});

	$effect(() => {
		if (layoutState) {
			layoutState.count =
				pageState.loading || pageState.error ? null : pageState.filteredUsers.length;
		}
	});
</script>

<div class="users-modal">
	<div class="users-toolbar">
		<input
			class="users-search"
			type="search"
			placeholder={locale.filterPlaceholder()}
			aria-label={locale.filterLabel()}
			autocomplete="off"
			bind:value={pageState.query}
		/>
		<a class="users-add" href="/tools/users/add">{locale.inviteHeading()}</a>
	</div>

	<div class="users-table-wrap">
		{#if pageState.loading}
			<div class="users-state" aria-busy="true">{locale.loading()}</div>
		{:else if pageState.error}
			<div class="users-state error" role="alert">
				{locale.errorLoading(pageState.error.description)}
			</div>
		{:else if pageState.filteredUsers.length > 0}
			<table class="users-table">
				<thead>
					<tr>
						<th class="col-pic"></th>
						<th>{locale.nameColumn()}</th>
						<th class="col-roles">{locale.rolesColumn()}</th>
					</tr>
				</thead>
				<tbody>
					{#each pageState.filteredUsers as user (user.id)}
						<tr>
							<td class="col-pic">
								{#if user.picture}
									<img src={user.picture} alt="" referrerpolicy="no-referrer" class="user-pic" />
								{:else}
									<span class="user-pic placeholder" aria-hidden="true"
										>{user.name.slice(0, 1).toUpperCase()}</span
									>
								{/if}
							</td>
							<td class="col-name">
								<a href="/tools/users/{user.id}">{user.name}</a>
							</td>
							<td class="col-roles">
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
		{:else}
			<div class="users-empty">
				{pageState.query.trim() ? locale.noMatches() : locale.noUsers()}
			</div>
		{/if}
	</div>
</div>

<style>
	.users-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.users-toolbar {
		flex: 0 0 auto;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
	}

	.users-search {
		flex: 1 1 auto;
		min-width: 0;
		height: 34px;
		padding: 0 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		outline: none;
	}

	.users-search:focus {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.users-search::placeholder {
		color: var(--text-muted);
	}

	.users-add {
		flex: 0 0 auto;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 34px;
		padding: 0 12px;
		border-radius: var(--radius-control);
		background: var(--accent);
		color: var(--text-inverse);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.users-add:hover {
		background: var(--accent-hover);
	}

	.users-add:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.users-table-wrap {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		overflow-x: auto;
	}

	.users-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.users-table thead th {
		position: sticky;
		top: 0;
		z-index: 1;
		background: var(--surface-solid);
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		text-align: left;
		padding: 9px 16px;
		border-bottom: 1px solid var(--border-strong);
		white-space: nowrap;
	}

	.users-table tbody td {
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		vertical-align: middle;
		color: var(--text-primary);
	}

	.users-table tbody tr:hover {
		background: var(--surface-hover);
	}

	.users-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.col-pic {
		width: 60px;
	}

	.user-pic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: 50%;
		object-position: center;
		object-fit: cover;
		overflow: hidden;
		vertical-align: middle;
	}

	.user-pic.placeholder {
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 12px;
		font-weight: 700;
	}

	.col-name {
		font-weight: 600;
	}

	.col-name a {
		color: inherit;
		text-decoration: none;
	}

	.col-name a:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.col-roles {
		width: 240px;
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

	.users-state,
	.users-empty {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.users-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.users-toolbar {
			padding: 10px 14px;
		}

		.users-table thead th,
		.users-table tbody td {
			padding-left: 14px;
			padding-right: 14px;
		}

		.col-roles {
			width: auto;
		}
	}
</style>
