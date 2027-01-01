import { getHeatMap, getTopUsers } from '$lib/api/stats';
import type { IError, IHeatMap, ITopUser } from '$lib/types';

export class PageState {
	loading = $state<boolean>(true);
	error = $state<IError | undefined>(undefined);
	heatmap = $state<IHeatMap[]>([]);
	contributors = $state<ITopUser[]>([]);

	init = async () => {
		const [heatRes, usersRes] = await Promise.all([getHeatMap(), getTopUsers()]);

		this.heatmap = heatRes.status === 200 && heatRes.data ? heatRes.data.heatmap : [];
		this.contributors = usersRes.status === 200 && usersRes.data ? usersRes.data.users : [];
		this.error = heatRes.error ?? usersRes.error;
		this.loading = false;
	};
}
