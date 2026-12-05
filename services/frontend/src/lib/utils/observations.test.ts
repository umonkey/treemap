import type { IObservation } from '$lib/types';
import { describe, expect, test } from 'vitest';
import {
	OBSERVATION_DEFECT_FIELDS,
	OBSERVATION_ECOLOGY_FIELDS,
	countObservations,
	hasObservationDefects
} from './observations';

const makeObservation = (overrides: Partial<IObservation> = {}): IObservation => ({
	id: 'obs-1',
	tree_id: 'tree-1',
	created_at: 0,
	created_by: 'user-1',
	bark_damage: false,
	dry_branches: false,
	leaking: false,
	root_damage: false,
	open_roots: false,
	bug_holes: false,
	topping: false,
	fungal_bodies: false,
	vfork: false,
	cavities: false,
	vines: false,
	inclined: false,
	nests: false,
	nesting_boxes: false,
	...overrides
});

describe('observations utils', () => {
	test('field lists cover all 11 defect fields and 3 ecology fields', () => {
		expect(OBSERVATION_DEFECT_FIELDS).toHaveLength(11);
		expect(OBSERVATION_ECOLOGY_FIELDS).toHaveLength(3);
	});

	test('countObservations returns 0 for null, undefined, or all-false observation', () => {
		expect(countObservations(null)).toBe(0);
		expect(countObservations(undefined)).toBe(0);
		expect(countObservations(makeObservation())).toBe(0);
	});

	test('countObservations counts both defect and ecology fields', () => {
		const obs = makeObservation({
			bark_damage: true,
			cavities: true,
			nests: true,
			nesting_boxes: true
		});

		expect(countObservations(obs)).toBe(4);
	});

	test('hasObservationDefects returns false for null, undefined, all-false, or ecology-only', () => {
		expect(hasObservationDefects(null)).toBe(false);
		expect(hasObservationDefects(undefined)).toBe(false);
		expect(hasObservationDefects(makeObservation())).toBe(false);
		expect(
			hasObservationDefects(makeObservation({ vines: true, nests: true, nesting_boxes: true }))
		).toBe(false);
	});

	test('hasObservationDefects returns true when any defect field is true', () => {
		for (const field of OBSERVATION_DEFECT_FIELDS) {
			expect(hasObservationDefects(makeObservation({ [field]: true }))).toBe(true);
		}
	});
});
