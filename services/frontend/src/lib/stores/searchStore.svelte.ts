import { mapBus } from '$lib/buses/mapBus';

class SearchStore {
	value = $state<string | undefined>(undefined);

	set = (v: string | undefined) => {
		this.value = v;
		console.debug(`[search] Search store updated: ${v}`);
		mapBus.emit('reload');
	};
}

export const searchStore = new SearchStore();
