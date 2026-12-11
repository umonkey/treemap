import type { ITree } from '$lib/types';
import { EntityStore } from './entityStore.svelte';

export const treeStore = new EntityStore<ITree>();
