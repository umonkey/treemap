import { beforeEach, describe, expect, it } from 'vitest';
import { EntityStore } from './entityStore.svelte';

interface TestEntity {
	id: string;
	name: string;
	details?: string;
	count?: number;
}

describe('EntityStore', () => {
	let store: EntityStore<TestEntity>;

	beforeEach(() => {
		store = new EntityStore<TestEntity>();
	});

	it('returns undefined for missing entities', () => {
		expect(store.get('missing')).toBeUndefined();
	});

	it('adds and retrieves entities by id', () => {
		store.add([
			{ id: '1', name: 'Oak' },
			{ id: '2', name: 'Pine', count: 3 }
		]);

		expect(store.get('1')).toEqual({ id: '1', name: 'Oak' });
		expect(store.get('2')).toEqual({ id: '2', name: 'Pine', count: 3 });
	});

	it('merges incoming fields with existing entity fields on add', () => {
		store.add([{ id: '1', name: 'Oak', details: 'Old bark', count: 2 }]);
		store.add([{ id: '1', name: 'White Oak', count: 5 }]);

		expect(store.get('1')).toEqual({
			id: '1',
			name: 'White Oak',
			details: 'Old bark',
			count: 5
		});
	});

	it('updates an existing entity via updater function', () => {
		store.add([{ id: '1', name: 'Oak', count: 1 }]);
		store.update('1', (current) => ({ ...current, count: (current.count ?? 0) + 1 }));

		expect(store.get('1')).toEqual({ id: '1', name: 'Oak', count: 2 });
	});

	it('ignores update when entity does not exist', () => {
		store.update('missing', (current) => ({ ...current, name: 'Updated' }));

		expect(store.get('missing')).toBeUndefined();
	});

	it('clears all stored entities', () => {
		store.add([{ id: '1', name: 'Oak' }]);
		store.clear();

		expect(store.get('1')).toBeUndefined();
		expect(store.items).toEqual({});
	});
});
