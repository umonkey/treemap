<script lang="ts">
	import AutoUploadCheckbox from '$lib/components/AutoUploadCheckbox.svelte';
</script>

<fieldset>
	<legend>Your mapping experience:</legend>
	<AutoUploadCheckbox />
</fieldset>

<style>
	fieldset {
		margin: var(--space-md) 0;
		padding: var(--space-sm) var(--space-md);
		border-radius: var(--radius-md);
	}
</style>
