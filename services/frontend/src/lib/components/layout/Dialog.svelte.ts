import { goto, routes } from '$lib/routes';

export class DialogState {
	handleClose = async () => {
		await goto(routes.home());
	};
}
