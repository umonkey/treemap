import type { IStats } from '$lib/types';

class StatsStore {
	value = $state<IStats | null>(null);

	set = (v: IStats | null) => {
		this.value = v;
	};
}

export const statsStore = new StatsStore();
