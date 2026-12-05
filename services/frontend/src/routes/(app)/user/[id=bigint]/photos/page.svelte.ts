import { getUserFiles } from '$lib/api/users';
import FALLBACK from '$lib/assets/tree.jpg';
import { ViewerHashController } from '$lib/components/photos/viewerHash';
import type { IGalleryItem, ITreeFile } from '$lib/types';
import { fileAttribution, formatDateShort } from '$lib/utils/strings';

export class UserPhotosPageState {
	loading = $state<boolean>(false);
	error = $state<string | null>(null);
	slides = $state<IGalleryItem[]>([]);
	cursor = $state<string | null>(null);
	hasMore = $state<boolean>(false);
	selected = $state<IGalleryItem | null>(null);

	#currentId: string | null = null;
	#seenIds = new Set<string>();
	#viewerHash = new ViewerHashController();

	public openViewer = (item: IGalleryItem) => {
		this.selected = item;
		this.#viewerHash.open(item.id);
	};

	public selectViewer = (item: IGalleryItem) => {
		this.selected = item;
		this.#viewerHash.select(item.id);
	};

	public closeViewer = () => {
		this.selected = null;
		this.#viewerHash.close();
	};

	public watchHash = () => this.#viewerHash.watch(this.#applyHashId);

	#applyHashId = (id: string | null) => {
		this.selected = id ? (this.slides.find((s) => s.id === id) ?? null) : null;
	};

	#syncFromHash = () => {
		const id = this.#viewerHash.readId();
		if (id) {
			this.#applyHashId(id);
		}
	};

	public reload = async (id: string) => {
		if (this.#currentId === id) {
			return;
		}

		this.#currentId = id;
		this.#seenIds.clear();
		this.slides = [];
		this.cursor = null;
		this.hasMore = false;
		this.error = null;
		this.selected = null;

		await this.loadMore(id);
	};

	public loadMore = async (id: string) => {
		if (this.loading || (this.slides.length > 0 && !this.hasMore)) {
			return;
		}

		this.loading = true;
		this.error = null;

		try {
			const res = await getUserFiles(id, this.cursor);
			if (this.#currentId !== id) {
				return;
			}

			if (res.status === 200 && res.data) {
				const added: IGalleryItem[] = [];
				for (const file of res.data.files) {
					if (this.#seenIds.has(file.id)) {
						continue;
					}
					this.#seenIds.add(file.id);
					added.push(this.formatSlide(file));
				}

				this.slides = [...this.slides, ...added];
				this.#syncFromHash();
				this.cursor = res.data.next_cursor ?? null;
				this.hasMore = Boolean(res.data.next_cursor);
			} else if (res.error) {
				this.error = res.error.description;
			}
		} catch (err) {
			console.error('Failed to load user photos:', err);
			this.error = String(err);
		} finally {
			this.loading = false;
		}
	};

	private formatSlide = (file: ITreeFile): IGalleryItem => {
		const label = file.added_at ? formatDateShort(file.added_at) : '';
		return {
			id: file.id,
			small: file.urls?.small ?? FALLBACK,
			large: file.urls?.large ?? file.urls?.small ?? FALLBACK,
			label,
			description: fileAttribution(file) || label
		};
	};
}
