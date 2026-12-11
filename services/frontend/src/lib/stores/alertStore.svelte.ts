import type { IAlert } from '$lib/api/alerts';
import { EntityStore } from './entityStore.svelte';

export const alertStore = new EntityStore<IAlert>();
export const getAlert = alertStore.get;
export const addAlerts = alertStore.add;
