<script lang="ts">
	import { locale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import Button from '$lib/ui/button/Button.svelte';

	const onClick = () => {
		authStore.set(undefined);
		goto(routes.home());
	};
</script>

<Button type="button" {onClick}>{locale.signOut()}</Button>
