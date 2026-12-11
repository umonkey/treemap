import { showError } from '$lib/errors';
import { locale } from '$lib/locale';
import { ls } from '$lib/utils/localStorage';

export interface IMapLayers {
	base: string | undefined;
	drone: boolean;
	alerts: boolean;
	panoramas: boolean;
	treeHints: boolean;
	water: boolean;
	genus: boolean;
	stickyPoints: boolean;
	center: boolean;
	missingHeight: boolean;
	missingDiameter: boolean;
	missingCircumference: boolean;
	missingObservations: boolean;
	missingPhotos: boolean;
}

const getDefaultState = (): IMapLayers => {
	return {
		base: 'light',
		drone: false,
		alerts: true,
		panoramas: false,
		treeHints: false,
		water: true,
		genus: true,
		stickyPoints: false,
		center: false,
		missingHeight: false,
		missingDiameter: false,
		missingCircumference: false,
		missingObservations: false,
		missingPhotos: false
	};
};

const getInitialState = (): IMapLayers => {
	const state: IMapLayers = {
		...getDefaultState(),
		...ls.read<Partial<IMapLayers>>('mapLayerStore')
	};

	return state.center === true ? state : { ...state, stickyPoints: false };
};

class MapLayerStore {
	state = $state<IMapLayers>(getInitialState());

	base = $derived(this.state?.base);
	drone = $derived(this.state?.drone);
	alerts = $derived(this.state?.alerts);
	panoramas = $derived(this.state?.panoramas);
	treeHints = $derived(this.state?.treeHints);
	water = $derived(this.state?.water);
	genus = $derived(this.state?.genus ?? true);
	stickyPoints = $derived((this.state?.stickyPoints ?? false) && this.state?.center === true);
	center = $derived(this.state?.center === true);

	missingQuery = $derived.by(() => {
		const l = this.state;
		const parts: string[] = [];
		if (l.missingHeight) parts.push('no:height');
		if (l.missingDiameter) parts.push('no:diameter');
		if (l.missingCircumference) parts.push('no:circumference');
		if (l.missingObservations) parts.push('no:observations');
		if (l.missingPhotos) parts.push('no:photo');
		return parts.join(' ');
	});

	private persist = () => {
		if (!ls.write('mapLayerStore', this.state)) {
			showError(locale.toastStorageError());
		}
	};

	set = (v: IMapLayers) => {
		this.state = v;
		this.persist();
	};

	update = (fn: (v: IMapLayers) => IMapLayers) => {
		this.set(fn(this.state));
	};

	patch = (partial: Partial<IMapLayers>) => {
		this.set({ ...this.state, ...partial });
	};
}

export const mapLayerStore = new MapLayerStore();

export const combineQuery = (
	search: string | null | undefined,
	missing: string
): string | undefined => {
	const combined = [search, missing].filter(Boolean).join(' ').trim();
	return combined || undefined;
};
