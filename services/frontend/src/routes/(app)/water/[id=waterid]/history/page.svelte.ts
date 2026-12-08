import { getWaterHistory } from '$lib/api/water';
import { addUsers } from '$lib/stores/userStore';
import type { IError, IWaterHistoryChange } from '$lib/types';

export class PageState {
	loading = $state<boolean>(true);
	error = $state<IError | undefined>(undefined);
	changes = $state<IWaterHistoryChange[]>([]);

	reload = async (id: string) => {
		try {
			this.loading = true;
			this.error = undefined;

			const res = await getWaterHistory(id);

			if (res.status === 200 && res.data) {
				addUsers(res.data.users);
				this.changes = res.data.props;
			} else {
				this.changes = [];
				this.error = res.error;
			}
		} finally {
			this.loading = false;
		}
	};
}
