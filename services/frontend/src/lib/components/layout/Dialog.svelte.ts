import { goto, routes } from '$lib/routes';

export class DialogState {
	query = $state('');

	handleInput = (value: string) => {
		this.query = value;
	};

	handleSearch = async (value: string) => {
		await goto(routes.searchQuery(value));
	};

	handleClose = async () => {
		await goto(routes.home());
	};
}
