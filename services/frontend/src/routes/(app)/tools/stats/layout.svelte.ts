import { getStats } from '$lib/api/stats';

export const STATS_CONTEXT_KEY = Symbol('stats-layout');

export class StatsLayoutState {
	totalTrees = $state<number | null>(null);

	private initialized = false;

	init = async () => {
		if (this.initialized) return;
		this.initialized = true;

		const res = await getStats();

		if (res.status === 200 && res.data) {
			this.totalTrees = res.data.count;
		}
	};
}
