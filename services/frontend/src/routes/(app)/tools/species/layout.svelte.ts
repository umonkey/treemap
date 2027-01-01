export const SPECIES_CONTEXT_KEY = Symbol('species-layout');

export class SpeciesLayoutState {
	count = $state<number | null>(null);
}
