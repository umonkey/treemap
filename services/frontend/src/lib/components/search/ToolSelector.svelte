<script lang="ts">
	import FormElement from '$lib/ui/form-element/FormElement.svelte';
	import { locale } from './ToolSelector.lang';
	import { ToolSelector } from './ToolSelector.svelte.ts';

	const componentState = new ToolSelector();

	$effect(() => componentState.init());
</script>

<FormElement label={locale.operationMode()}>
	<select
		value={componentState.activeTool}
		onchange={(e) =>
			componentState.selectTool(Number((e.currentTarget as HTMLSelectElement).value))}
	>
		{#each componentState.tools as tool (tool.id)}
			<option value={tool.id}>{tool.label}</option>
		{/each}
	</select>
</FormElement>
