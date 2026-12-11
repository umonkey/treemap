import type { IUser } from '$lib/types';
import { EntityStore } from './entityStore.svelte';

export const userStore = new EntityStore<IUser>();
export const getUser = userStore.get;
export const addUsers = userStore.add;
