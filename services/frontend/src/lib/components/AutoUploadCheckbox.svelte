<script lang="ts">
	import { locale } from '$lib/locale';
	import { uploadStore } from '$lib/stores/upload.svelte';
	import CheckInput from '$lib/ui/check-input/CheckInput.svelte';

	const onChange = (value: boolean) => {
		uploadStore.setAutoupload(value);
	};
</script>

<CheckInput value={uploadStore.autoupload} label={locale.uploadsAuto()} {onChange} />
