<script lang="ts">
	import { untrack } from 'svelte';
	import UserHeatMap from '$lib/components/heat/UserHeatMap.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale } from '$lib/locale';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import ProfileHeader from './ProfileHeader.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		untrack(() => pageState.reload());
	});
</script>

{#if pageState.loading}
	<div class="profile-state" aria-busy="true"><SpinnerIcon /></div>
{:else if pageState.statusCode === 401}
	<div class="profile-state signed-out">
		<p>{locale.profileSignInPrompt()}</p>
		<SignInButton />
	</div>
{:else if pageState.error}
	<div class="profile-state error" role="alert">{pageState.error.description}</div>
{:else if pageState.data}
	<div class="profile-content">
		<ProfileHeader name={pageState.data.user.name} userpic={pageState.data.user.picture} />

		<div class="profile-heatmap">
			<UserHeatMap id={pageState.data.user.id} />
		</div>
	</div>
{/if}

<style>
	.profile-content {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.profile-heatmap {
		padding: 12px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		overflow: hidden;
	}

	.profile-state {
		display: flex;
		align-items: center;
		justify-content: center;
		min-height: 160px;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.profile-state :global(svg) {
		width: 20px;
		height: 20px;
	}

	.profile-state.signed-out {
		flex-direction: column;
		gap: 12px;
		text-align: center;
	}

	.profile-state.signed-out p {
		margin: 0;
		color: var(--text-secondary);
		font-size: var(--text-sm);
	}

	.profile-state.error {
		color: var(--color-danger);
	}
</style>
