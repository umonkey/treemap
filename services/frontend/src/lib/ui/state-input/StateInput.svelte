<script lang="ts">
	import { locale } from '$lib/locale';
	import DropdownInput from '$lib/ui/dropdown-input/DropdownInput.svelte';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';

	const {
		value,
		label = true,
		onChange
	}: {
		value: string;
		label?: boolean;
		onChange: (value: string) => void;
	} = $props();

	const states = $derived([
		{ id: 'unknown', label: locale.stateUnknown() },
		{ id: 'alive', label: locale.stateAlive() },
		{ id: 'dead', label: locale.stateDead() },
		{ id: 'gone', label: locale.stateGone() },
		{ id: 'stump', label: locale.stateStump() },
		{ id: 'replaced', label: locale.stateReplaced() },
		{ id: 'error', label: locale.stateError() }
	]);
</script>

<FormElement label={label ? locale.stateLabel() : undefined}>
	<DropdownInput {value} options={states} ariaLabel={locale.stateLabel()} {onChange} />
</FormElement>
