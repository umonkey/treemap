import { getTree, updateTree } from '$lib/api/trees';
import { DEFAULT_TREE } from '$lib/constants';
import { showError } from '$lib/errors';
import { goto, routes } from '$lib/routes';
import type { ITree, ITreeUpdatePayload } from '$lib/types';

export class PageState {
	tree = $state<ITree>(DEFAULT_TREE);
	updated = $state<ITree>(DEFAULT_TREE);
	loading = $state<boolean>(true);
	saving = $state<boolean>(false);
	currentId = $state<string>('');

	reload = async (id: string) => {
		if (this.currentId === id) return;
		this.currentId = id;
		this.loading = true;

		try {
			const res = await getTree(id);
			if (res.status === 200 && res.data) {
				console.debug('[edit form] Tree data loaded.');
				this.tree = res.data;
				this.updated = { ...res.data };
				this.loading = false;
			}
		} catch (err) {
			console.error('Failed to reload tree data:', err);
		}
	};

	handleSpeciesChange = (value: string) => {
		this.updated.species = value;
	};

	handleHeightChange = (value: number) => {
		this.updated.height = value;
	};

	handleDiameterChange = (value: number) => {
		this.updated.diameter = value;
	};

	handleCircumferenceChange = (value: number) => {
		this.updated.circumference = value;
	};

	handleStateChange = (value: string) => {
		this.updated.state = value;
	};

	handleNotesChange = (value: string) => {
		this.updated.notes = value;
	};

	handleYearChange = (value: number) => {
		this.updated.year = value;
	};

	handleAddressChange = (value: string) => {
		this.updated.address = value || null;
		console.debug(`[edit form] Address updated to: ${value}`);
	};

	private buildUpdatePayload = (): ITreeUpdatePayload => {
		const payload: ITreeUpdatePayload = {};

		if (this.updated.species !== this.tree.species) {
			payload.species = this.updated.species;
		}
		if (this.updated.height !== this.tree.height) {
			payload.height = this.updated.height;
		}
		if (this.updated.diameter !== this.tree.diameter) {
			payload.diameter = this.updated.diameter;
		}
		if (this.updated.circumference !== this.tree.circumference) {
			payload.circumference = this.updated.circumference;
		}
		if (this.updated.state !== this.tree.state) {
			payload.state = this.updated.state;
		}
		if (this.updated.lat !== this.tree.lat || this.updated.lon !== this.tree.lon) {
			payload.lat = this.updated.lat;
			payload.lon = this.updated.lon;
		}
		if (this.updated.notes !== this.tree.notes) {
			payload.notes = this.updated.notes;
		}
		if (this.updated.year !== this.tree.year) {
			payload.year = this.updated.year;
		}
		if (this.updated.address !== this.tree.address) {
			payload.address = this.updated.address;
		}

		return payload;
	};

	handleConfirm = async () => {
		const payload = this.buildUpdatePayload();
		if (Object.keys(payload).length === 0) {
			await goto(routes.treeDetails(this.updated.id));
			return;
		}

		this.saving = true;

		try {
			const res = await updateTree(this.updated.id, payload);

			if (res.status >= 200 && res.status < 400) {
				goto(routes.treeDetails(this.updated.id));
			} else {
				console.error(`Error ${res.status} updating tree.`, res);
				showError(res.error?.description || `Error ${res.status} updating tree.`);
			}
		} catch (err) {
			console.error('Failed to update tree:', err);
			showError('Failed to update tree.');
		} finally {
			this.saving = false;
		}
	};

	handleCancel = async () => {
		await goto(routes.treeDetails(this.tree.id));
	};
}
