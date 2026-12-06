<script lang="ts">
	import { locale } from '$lib/locale';
	import NumberInput from '../number-input/NumberInput.svelte';

	const { value, onChange } = $props<{
		value: number | null;
		onChange: (value: number) => void;
	}>();
</script>

<NumberInput label={locale.yearLabel()} {value} {onChange} />
