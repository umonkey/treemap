<script lang="ts">
	import { locale } from '$lib/locale';
	import NumberInput from '$lib/ui/number-input/NumberInput.svelte';

	const { value, autofocus, onChange } = $props<{
		value: number | null;
		autofocus?: boolean;
		onChange: (value: number) => void;
	}>();
</script>

<NumberInput label={locale.heightLabel()} {value} {onChange} {autofocus} placeholder="0.0" />
