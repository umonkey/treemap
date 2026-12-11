import type { IWaterSource } from '$lib/types';
import { EntityStore } from './entityStore.svelte';

export const waterStore = new EntityStore<IWaterSource>();
