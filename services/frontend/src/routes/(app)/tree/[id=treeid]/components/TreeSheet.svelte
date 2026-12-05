<script lang="ts">
	import type { ITree } from '$lib/types';
	import { formatSpecies, formatState } from '$lib/utils/trees';
	import { locale } from '$lib/locale';

	const { tree } = $props<{
		tree: ITree;
	}>();
</script>

<table class="tree-sheet">
	<tbody>
		<tr>
			<th>{locale.speciesLabel()}</th>
			<td>{formatSpecies(tree.species)}</td>
		</tr>
		<tr>
			<th>{locale.stateLabel()}</th>
			<td>{formatState(tree.state)}</td>
		</tr>
		<tr>
			<th>{locale.addressLabel()}</th>
			<td>{tree.address ?? locale.addressUnknown()}</td>
		</tr>
	</tbody>
</table>

<style>
	.tree-sheet {
		width: 100%;
		border-collapse: separate;
		border-spacing: 0;
		border: 1px solid var(--sep-color);
		border-radius: 0.5rem;
		overflow: hidden;
		font-size: 0.875rem;
	}

	tr:not(:last-child) th,
	tr:not(:last-child) td {
		border-bottom: 1px solid var(--sep-color);
	}

	th {
		padding: 8px 12px;
		text-align: left;
		font-weight: 500;
		color: var(--text-color-inactive);
		white-space: nowrap;
		vertical-align: top;
	}

	td {
		padding: 8px 12px;
		text-align: right;
		color: var(--text-color);
		vertical-align: top;
	}
</style>
