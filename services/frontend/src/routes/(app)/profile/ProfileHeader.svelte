<script lang="ts">
	import UserPic from '$lib/components/layout/UserPic.svelte';
	import SignOutButton from './SignOutButton.svelte';

	const { name, userpic } = $props<{
		name: string;
		userpic: string;
	}>();
</script>

<div class="profile-header">
	<UserPic src={userpic} {name} alt="userpic" class="profile-avatar" />

	<div class="profile-meta">
		<h1>Welcome, {name}</h1>
		<SignOutButton />
	</div>
</div>

<style>
	.profile-header {
		display: flex;
		flex-direction: row;
		align-items: center;
		gap: 14px;
		min-width: 0;
	}

	:global(.profile-avatar) {
		width: 64px;
		height: 64px;
		border-radius: 50%;
		flex: 0 0 auto;
		display: block;
		object-fit: cover;
		object-position: center;
		box-shadow: var(--shadow-sm);
	}

	.profile-meta {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		min-width: 0;
	}

	h1 {
		margin: 0;
		color: var(--text-primary);
		font-size: var(--text-md);
		font-weight: 700;
		line-height: 1.25;
		overflow-wrap: anywhere;
	}

	@media screen and (max-width: 767px) {
		:global(.profile-avatar) {
			width: 56px;
			height: 56px;
		}
	}
</style>
