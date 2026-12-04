import type { IObservation } from '$lib/types';

export const OBSERVATION_DEFECT_FIELDS = [
	'bark_damage',
	'dry_branches',
	'leaking',
	'root_damage',
	'open_roots',
	'bug_holes',
	'topping',
	'fungal_bodies',
	'vfork',
	'cavities',
	'vines',
	'inclined'
] as const satisfies readonly (keyof IObservation)[];

export const OBSERVATION_ECOLOGY_FIELDS = [
	'nests',
	'nesting_boxes'
] as const satisfies readonly (keyof IObservation)[];

const ALL_OBSERVATION_FIELDS = [
	...OBSERVATION_DEFECT_FIELDS,
	...OBSERVATION_ECOLOGY_FIELDS
] as const;

export const countObservations = (observation: IObservation | null | undefined): number => {
	if (!observation) {
		return 0;
	}

	let count = 0;
	for (const field of ALL_OBSERVATION_FIELDS) {
		if (observation[field] === true) {
			count += 1;
		}
	}
	return count;
};

export const hasObservationDefects = (observation: IObservation | null | undefined): boolean => {
	if (!observation) {
		return false;
	}

	return OBSERVATION_DEFECT_FIELDS.some((field) => observation[field] === true);
};
