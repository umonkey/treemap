<script lang="ts">
	import Button from '$lib/ui/button/Button.svelte';
	import { locale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';

	const onClick = () => {
		authStore.set(undefined);
		goto(routes.home());
	};
</script>

<Button type="secondary" {onClick}>{locale.signOut()}</Button>
