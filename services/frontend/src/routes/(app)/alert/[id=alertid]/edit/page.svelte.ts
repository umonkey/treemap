import { updateAlert, type IAlert } from '$lib/api/alerts';
import { mapBus } from '$lib/buses/mapBus';
import { goto, routes } from '$lib/routes';
import { locale } from './lang';

export class PageState {
	description = $state<string>('');
	editable = $state<boolean>(false);
	saving = $state<boolean>(false);
	error = $state<string>('');
	currentId = $state<string>('');

	canSave = $derived(this.editable && this.description.trim().length > 0 && !this.saving);

	init = (alert: IAlert) => {
		if (this.currentId === alert.id) {
			return;
		}

		this.currentId = alert.id;
		this.error = '';

		if (!alert.editable) {
			this.editable = false;
			this.description = '';
			this.error = locale.notEditable();
			return;
		}

		this.editable = true;
		this.description = alert.description ?? '';
	};

	handleSave = async (id: string, onUpdated: (alert: IAlert) => void) => {
		if (!this.canSave) return;

		this.saving = true;
		this.error = '';

		try {
			const res = await updateAlert(id, {
				description: this.description.trim()
			});

			if (res.status >= 200 && res.status < 400 && res.data) {
				onUpdated(res.data);
				mapBus.emit('reload');
				await goto(routes.alertDetails(id));
			} else {
				console.error(`Error ${res.status} updating the alert.`, res);
				this.error = res.error?.description || locale.saveFailed();
			}
		} catch (err) {
			console.error('Failed to update the alert.', err);
			this.error = locale.saveFailed();
		} finally {
			this.saving = false;
		}
	};

	handleCancel = async (id: string) => {
		await goto(routes.alertDetails(id));
	};
}
