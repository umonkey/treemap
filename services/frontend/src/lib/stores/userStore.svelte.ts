import type { IUserRead } from '$lib/types';
import { EntityStore } from './entityStore.svelte';

export const userStore = new EntityStore<IUserRead>();
