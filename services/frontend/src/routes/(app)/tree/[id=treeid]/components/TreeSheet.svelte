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
		border: 1px solid var(--color-sep);
		border-radius: var(--radius-md);
		overflow: hidden;
		font-size: var(--text-sm);
	}

	tr:not(:last-child) th,
	tr:not(:last-child) td {
		border-bottom: 1px solid var(--color-sep);
	}

	th {
		padding: var(--space-sm) var(--space-md);
		text-align: left;
		font-weight: 500;
		color: var(--color-text-muted);
		white-space: nowrap;
		vertical-align: top;
	}

	td {
		padding: var(--space-sm) var(--space-md);
		text-align: right;
		color: var(--color-text);
		vertical-align: top;
	}
</style>
