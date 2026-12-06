<script lang="ts">
	import UserPic from '$lib/components/layout/UserPic.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import SignOutButton from './SignOutButton.svelte';

	const { name, userpic } = $props<{
		name: string;
		userpic: string;
	}>();
</script>

<div class="container">
	<div class="header">
		<UserPic src={userpic} {name} alt="userpic" class="userpic-header" />

		<div class="data">
			<h1>Welcome, {name}</h1>

			<Buttons>
				<SignOutButton />
			</Buttons>
		</div>
	</div>
</div>

<style>
	.header {
		display: flex;
		flex-direction: row;
		gap: var(--space-md);
	}

	:global(.userpic-header) {
		width: 90px;
		height: 90px;
		border-radius: 50%;
		display: block;
		box-shadow: var(--shadow-md);
		z-index: 2;
		object-position: center;
		object-fit: cover;
	}

	.container {
		position: relative;
		z-index: 2;
	}

	h1 {
		font-weight: 800;
		font-size: var(--text-xl);
		margin: 0;
	}

	.data {
		display: flex;
		flex-direction: column;
		gap: var(--space-md);
	}

	@media (max-width: 1023px) {
		h1 {
			font-size: var(--text-lg);
			margin: 0;
		}
	}
</style>
