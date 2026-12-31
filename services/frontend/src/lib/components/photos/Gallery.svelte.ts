import { getPhotos } from '$lib/api/photos';
import FALLBACK from '$lib/assets/tree.jpg';
import { uploadBus } from '$lib/buses/upload';
import { db, type UploadTarget } from '$lib/db';
import { locale } from '$lib/locale';
import { locale as photosLocale } from './photos.lang';
import { authStore } from '$lib/stores/authStore.svelte';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IGalleryItem, ITreeFile } from '$lib/types';
import { processUploadQueue, queuePhotos } from '$lib/upload';
import { findSpeciesPhotos } from '$lib/utils/photos';
import { fileAttribution, formatDateShort } from '$lib/utils/strings';
import { liveQuery } from 'dexie';
import { ViewerHashController } from './viewerHash';

export type QueuedPhoto = {
	id: number;
	src: string;
	busy: boolean;
};

export class Gallery {
	loading = $state<boolean>(true);
	error = $state<string | null>(null);
	slides = $state<IGalleryItem[]>([]);
	queue = $state<QueuedPhoto[]>([]);
	currentId = $state<string | null>(null);
	selected = $state<IGalleryItem | null>(null);
	dragging = $state<boolean>(false);
	/** What the gallery's photos belong to. */
	targetType: UploadTarget = 'tree';
	/** Explicit upload permission; when unset the `photo:create` permission is used. */
	canUpload: boolean | undefined = undefined;
	private species = '';
	private currentTarget: UploadTarget = 'tree';
	private dragDepth = 0;
	private viewerHash = new ViewerHashController();

	/** Configure the gallery target before loading it. */
	configure = (targetType: UploadTarget, canUpload?: boolean) => {
		this.targetType = targetType;
		this.canUpload = canUpload;
	};

	openViewer = (item: IGalleryItem) => {
		this.selected = item;
		this.viewerHash.open(item.id);
	};

	selectViewer = (item: IGalleryItem) => {
		this.selected = item;
		this.viewerHash.select(item.id);
	};

	closeViewer = () => {
		this.selected = null;
		this.viewerHash.close();
	};

	watchHash = () => this.viewerHash.watch(this.applyHashId);

	private applyHashId = (id: string | null) => {
		this.selected = id ? (this.slides.find((s) => s.id === id) ?? null) : null;
	};

	private syncFromHash = () => {
		const id = this.viewerHash.readId();
		if (id) this.applyHashId(id);
	};

	private canEdit = (): boolean => this.canUpload ?? authStore.hasPermission('photo:create');

	// Only file drags (from the OS or a file manager) should activate the drop
	// zone; in-page element drags must keep their default behaviour.
	private isFileDrag = (event: DragEvent): boolean =>
		Array.from(event.dataTransfer?.types ?? []).includes('Files');

	handleDragOver = (event: DragEvent) => {
		if (!this.canEdit() || !this.isFileDrag(event)) return;

		event.preventDefault();
		if (event.dataTransfer) event.dataTransfer.dropEffect = 'copy';

		// Firefox often reports an empty `types` list on the first `dragenter`, so
		// the highlight is driven by `dragover`, where the file types are reliable.
		this.dragging = true;
	};

	handleDragEnter = (event: DragEvent) => {
		if (!this.canEdit()) return;

		// Track the depth unconditionally so every `dragleave` has a matching
		// `dragenter`; only file drags may prevent the default or highlight.
		this.dragDepth++;

		if (this.isFileDrag(event)) {
			event.preventDefault();
			this.dragging = true;
		}
	};

	handleDragLeave = () => {
		if (!this.canEdit()) return;
		this.dragDepth = Math.max(0, this.dragDepth - 1);
		if (this.dragDepth === 0) this.dragging = false;
	};

	handleDrop = async (targetId: string, event: DragEvent, targetType = this.targetType) => {
		if (!this.canEdit()) return; // Let the browser handle drops for non-editors.

		event.preventDefault();
		this.dragDepth = 0;
		this.dragging = false;

		const files = Array.from(event.dataTransfer?.files ?? []).filter((file) =>
			file.type.startsWith('image/')
		);

		if (files.length > 0) {
			await queuePhotos(targetType, targetId, files);
		}
	};

	startUpload = () => {
		processUploadQueue();
	};

	reload = async (id: string, species: string) => {
		if (
			this.currentId === id &&
			this.species === species &&
			this.currentTarget === this.targetType
		) {
			return;
		}

		this.currentId = id;
		this.species = species;
		this.currentTarget = this.targetType;
		await this.fetch(id, false);
	};

	private fetch = async (id: string, silent: boolean) => {
		if (!silent) this.loading = true;

		try {
			const res = await getPhotos(this.targetType, id);

			if (res.status === 200 && res.data) {
				this.slides = this.formatSlides(res.data);
				this.syncFromHash();
				this.error = null;
			} else if (res.error && !silent) {
				this.error = res.error.description;
			}
		} catch (err) {
			console.error('Failed to load gallery slides:', err);
			if (!silent) this.error = String(err);
		} finally {
			if (!silent) this.loading = false;
		}
	};

	watchUploads = (id: string, targetType = this.targetType) => {
		if (!id) return;

		let timer: ReturnType<typeof setTimeout> | undefined;

		const handler = (payload: { targetType: UploadTarget; targetId: string }) => {
			if (payload.targetType !== targetType || payload.targetId !== id) return;

			if (timer) clearTimeout(timer);

			timer = setTimeout(() => {
				timer = undefined;
				void this.fetch(id, true);
			}, 2000);
		};

		uploadBus.on('success', handler);

		return () => {
			uploadBus.off('success', handler);
			if (timer) clearTimeout(timer);
		};
	};

	watchQueue = (id: string, targetType = this.targetType) => {
		if (!id) return;

		const query = liveQuery(() =>
			db.uploads
				.where('target_id')
				.equals(id.toString())
				.filter((upload) => upload.target_type === targetType)
				.toArray()
		);

		const subscription = query.subscribe({
			next: (data) => {
				// Cleanup existing URLs to avoid memory leaks.
				this.queue.forEach((q) => URL.revokeObjectURL(q.src));

				this.queue = data
					.map((item) => {
						const preview = item.thumbnail ?? item.image;

						return {
							id: item.id!,
							src: preview ? URL.createObjectURL(preview) : FALLBACK,
							busy: item.status === 'uploading',
							created_at: item.created_at
						};
					})
					.sort((a, b) => b.created_at - a.created_at || b.id - a.id)
					.map((item): QueuedPhoto => ({ id: item.id, src: item.src, busy: item.busy }));
			},
			error: (err) => console.error('Failed to load upload queue:', err)
		});

		return () => {
			subscription.unsubscribe();
			this.queue.forEach((q) => URL.revokeObjectURL(q.src));
		};
	};

	// Real photos come first, followed by the species examples. Both are shaped as
	// gallery items so the component can render a single, uniform list.
	private formatSlides = (files: ITreeFile[]): IGalleryItem[] => {
		const photos = files.map((file: ITreeFile): IGalleryItem => {
			const label = this.label(file);
			const dateLabel = file.added_at ? formatDateShort(file.added_at) : '';
			const user = file.added_by ? userStore.get(file.added_by) : undefined;

			return {
				id: file.id,
				small: file.urls?.small ?? FALLBACK,
				large: file.urls?.large ?? file.urls?.small ?? FALLBACK,
				label,
				description: fileAttribution(file) || dateLabel,
				...(user && file.added_by && file.added_at
					? {
							authorId: file.added_by,
							authorName: user.name,
							dateLabel
						}
					: {})
			};
		});

		const examples = findSpeciesPhotos(this.species).map(
			(url: string, index: number): IGalleryItem => {
				return {
					id: `example-${index}`,
					small: url,
					large: url,
					label: locale.photoExample(),
					description: locale.photoExampleDescription()
				};
			}
		);

		return [...photos, ...examples];
	};

	private label = (file: ITreeFile): string => {
		if (!file.ai_category) {
			return '';
		}

		return photosLocale.categoryLabel(file.ai_category);
	};
}
