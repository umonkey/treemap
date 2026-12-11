<script lang="ts">
	import { locale } from '$lib/locale';
	import DropdownInput from '$lib/ui/dropdown-input/DropdownInput.svelte';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';

	const { value, onChange } = $props<{
		value: number;
		onChange: (value: string) => void;
	}>();

	const options = $derived([
		{ id: '31536000', label: locale.ageYear() },
		{ id: '2592000', label: locale.ageMonth() },
		{ id: '604800', label: locale.ageWeek() },
		{ id: '172800', label: locale.age2Days() },
		{ id: '86400', label: locale.ageDay() }
	]);
</script>

<FormElement label={locale.ageLabel()} hint={locale.ageHint()}>
	<DropdownInput value={value.toString()} {options} ariaLabel={locale.ageLabel()} {onChange} />
</FormElement>
