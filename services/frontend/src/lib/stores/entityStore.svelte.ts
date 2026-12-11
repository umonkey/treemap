/**
 * Reactive rune-based entity cache keyed by `id`.
 * Incoming items are shallow-merged with any existing entry so partial
 * payloads do not clobber detail-only fields.
 */
export class EntityStore<T extends { id: string }> {
	items = $state<Record<string, T>>({});

	get = (id: string): T | undefined => {
		return this.items[id];
	};

	add = (entities: T[]): void => {
		for (const entity of entities) {
			const existing = this.items[entity.id];
			this.items[entity.id] = existing ? { ...existing, ...entity } : { ...entity };
		}
	};

	update = (id: string, updater: (current: T) => T): void => {
		const current = this.items[id];

		if (current) {
			this.items[id] = updater(current);
		}
	};

	clear = (): void => {
		this.items = {};
	};
}
