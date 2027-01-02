<script lang="ts">
	import '@fontsource-variable/inter';
	import { languageStore } from '$lib/stores/languageStore.svelte';
	import { type BeforeInstallPromptEvent, pwaStore } from '$lib/stores/pwaStore.svelte';
	import { settingsState } from '$lib/stores/settings.svelte';
	import { themeStore } from '$lib/stores/themeStore.svelte';
	import { initUploadQueue } from '$lib/upload';
	import { validateStoredToken } from '$lib/utils/auth';
	import { initBackgroundReminders } from '$lib/utils/notifications';
	import { shakeDetector } from '$lib/utils/shake.svelte';
	import { Toaster } from 'svelte-sonner';
	import { onMount } from 'svelte';

	import GoogleTracker from '$lib/components/GoogleTracker.svelte';
	import WakeGuard from '$lib/components/screen-lock/WakeGuard.svelte';

	import '$lib/styles/variables.css';
	import '$lib/styles/colors.css';
	import '$lib/styles/fonts.css';
	import '$lib/styles/defaults.css';

	const { children } = $props();

	$effect(() => {
		document.documentElement.lang = languageStore.code;
	});

	onMount(() => {
		validateStoredToken();
		settingsState.load();
		initUploadQueue();
		initBackgroundReminders();
		shakeDetector.init();
		themeStore.init();

		window.addEventListener('beforeinstallprompt', (e) => {
			e.preventDefault();
			pwaStore.set(e as BeforeInstallPromptEvent);
			console.debug('[pwa] Install event stored.');
		});

		return () => {
			themeStore.destroy();
		};
	});
</script>

{@render children()}

<WakeGuard />
<Toaster position="bottom-left" richColors closeButton />
<GoogleTracker />
