import { languageStore, type LangCode } from '$lib/stores/languageStore.svelte';

export type { LangCode };

class EnglishLocale {
	public readonly lang: string = 'en';

	public appTitle(): string {
		return 'Tree Map';
	}

	public homeTitle(): string {
		return 'Tree Map';
	}

	public sideHome(): string {
		return 'Home';
	}

	public sideSearch(): string {
		return 'Search';
	}

	public sideUpdates(): string {
		return 'Recent updates';
	}

	public sideSaved(): string {
		return 'Bookmarks';
	}

	public sideStats(): string {
		return 'Statistics';
	}

	public sideTools(): string {
		return 'More tools';
	}

	public toolsHeading(): string {
		return 'Explore additional tools';
	}

	public sideProfile(): string {
		return 'Profile';
	}

	public sideSignIn(): string {
		return 'Sign in';
	}

	public addAlertTitle(): string {
		return 'Add alert';
	}

	public sideAbout(): string {
		return 'About';
	}

	public sideData(): string {
		return 'Data';
	}

	public sideBugs(): string {
		return 'Bugs';
	}

	public sidePrivacy(): string {
		return 'Privacy';
	}

	public sideInstallApp(): string {
		return 'Install App';
	}

	public sideStatsMessage(count: number): string {
		return `There are ${count} trees in our database.`;
	}

	public searchTitle(): string {
		return 'Search';
	}

	public reportTitle(): string {
		return 'Street Report';
	}

	public searchPrompt(count?: number): string {
		return count ? `Search ${count.toLocaleString()} trees...` : 'Search trees...';
	}

	public searchLink(query: string): string {
		return `Search the map for "${query}"`;
	}

	public searchMissingHeight(): string {
		return 'height missing';
	}

	public searchMissingCanopy(): string {
		return 'crown diameter missing';
	}

	public searchMissingCircumference(): string {
		return 'circumference missing';
	}

	public searchMissingObservations(): string {
		return 'observations missing';
	}

	public searchMissingPhotos(): string {
		return 'photos missing';
	}

	public updatesNewTitle(): string {
		return 'New Trees';
	}

	public savedTitle(): string {
		return 'Bookmarked trees';
	}

	public updatesAdded(): string {
		return 'Added';
	}

	public updatesIssues(): string {
		return 'Issues';
	}

	public updatesIssuesEmpty(): string {
		return 'No open issues.';
	}

	public tabPhotos(): string {
		return 'Photos';
	}

	public photosLoading(): string {
		return 'Loading photos...';
	}

	public photosError(): string {
		return 'Error loading photos.';
	}

	public addressLabel(): string {
		return 'Address';
	}

	public addressUnknown(): string {
		return 'Unknown address';
	}

	public userUnknown(): string {
		return 'Unknown user';
	}

	public commentSystem(): string {
		return 'System';
	}

	public profileTrees(count: number): string {
		return `${count} trees`;
	}

	public profilePhotos(count: number): string {
		return `${count} photos`;
	}

	public signOut(): string {
		return 'Sign out';
	}

	public signInWithGoogle(): string {
		return 'Sign In with Google';
	}

	public profileSignInPrompt(): string {
		return 'You need to sign in to access your profile.';
	}

	public addTitle(): string {
		return 'Add Tree';
	}

	public addRowTitle(): string {
		return 'Add a row of trees';
	}

	public addConfirmButton(): string {
		return 'Add tree';
	}

	public addButton(): string {
		return 'Add';
	}

	public addQuickAddButton(): string {
		return 'Quick add';
	}

	public waterAddTitle(): string {
		return 'Add water source';
	}

	public copyCoordinates(): string {
		return 'Copy coordinates';
	}

	public copyId(): string {
		return 'Copy id';
	}

	public downloadData(): string {
		return 'Download data';
	}

	public waterAddButton(): string {
		return 'Add';
	}

	public waterTitle(): string {
		return 'Water source';
	}

	public waterMoveTitle(): string {
		return 'Move water source';
	}

	public waterMoveButton(): string {
		return 'Move';
	}

	public waterStatus(status: string): string {
		switch (status) {
			case 'operational':
				return 'operational';
			case 'dead':
				return 'dead';
			case 'gone':
				return 'gone';
			default:
				return status;
		}
	}

	public waterAddedAt(date: string): string {
		return `Added: ${date}`;
	}

	public waterNotFound(): string {
		return 'Water source not found.';
	}

	public addRowConfirmButton(count: number): string {
		return `Add ${count} trees`;
	}

	public addRowStartPoint(): string {
		return 'Set start';
	}

	public addRowEndPoint(): string {
		return 'Set end';
	}

	public setPoint(): string {
		return 'Set';
	}

	public addCancelButton(): string {
		return 'Cancel';
	}

	public addConfirmLocation(): string {
		return 'Confirm location';
	}

	public editTitle(): string {
		return 'Edit Tree';
	}

	public speciesLabel(): string {
		return 'Species';
	}

	public streetLabel(): string {
		return 'Street';
	}

	public speciesPrompt(): string {
		return 'Type a latin or local name';
	}

	public speciesHint(): string {
		return 'Enter the latin genus of the tree.';
	}

	public streetHint(): string {
		return 'Enter the English name of the street.';
	}

	public heightLabel(): string {
		return 'Height, m';
	}

	public rowSizeLabel(): string {
		return 'Trees in the row';
	}

	public canopyLabel(): string {
		return 'Canopy diameter, m';
	}

	public circumferenceLabel(): string {
		return 'Trunk circumference, cm';
	}

	public circumferenceHint(): string {
		return 'Measure at chest level, aka 120 cm from the ground. If there are multiple trunks, measure the thickest one.';
	}

	public stateLabel(): string {
		return 'State';
	}

	public statusLabel(): string {
		return 'Status';
	}

	public stateUnknown(): string {
		return 'unknown';
	}

	public stateAlive(): string {
		return 'alive';
	}

	public stateError(): string {
		return 'error';
	}

	public stateDead(): string {
		return 'dead';
	}

	public stateGone(): string {
		return 'gone';
	}

	public stateStump(): string {
		return 'stump';
	}

	public stateReplaced(): string {
		return 'replaced';
	}

	public treeStateBadgeFair(): string {
		return 'Fair';
	}

	public treeStateBadgePoor(): string {
		return 'Poor';
	}

	public treeStateBadgeDead(): string {
		return 'Dead';
	}

	public treeStateBadgeStump(): string {
		return 'Stump';
	}

	public treeStateBadgeGone(): string {
		return 'Gone';
	}

	public treeStateBadgeReplaced(): string {
		return 'Replaced';
	}

	public actionLike(): string {
		return 'Like';
	}

	public actionShare(): string {
		return 'Share';
	}

	public actionOsm(): string {
		return 'OSM';
	}

	public actionEdit(): string {
		return 'Edit';
	}

	public actionMove(): string {
		return 'Move';
	}

	public actionReplace(): string {
		return 'Replace';
	}

	public actionMore(): string {
		return 'More actions';
	}

	public actionSave(): string {
		return 'Save';
	}

	public metricHeightTitle(): string {
		return 'Total height';
	}

	public editSpeciesTitle(): string {
		return 'Edit species';
	}

	public editAlertTitle(): string {
		return 'Edit alert';
	}

	public editWaterTitle(): string {
		return 'Edit water source';
	}

	public metricDiameterTitle(): string {
		return 'Crown spread';
	}

	public metricCircumferenceTitle(): string {
		return 'Trunk girth';
	}

	public changeHistory(): string {
		return 'Change history';
	}

	public columnDate(): string {
		return 'Date';
	}

	public columnValue(): string {
		return 'Value';
	}

	public columnUser(): string {
		return 'User';
	}

	public yearLabel(): string {
		return 'Year planted';
	}

	public notesLabel(): string {
		return 'Description';
	}

	public objectIdLabel(): string {
		return 'Object ID';
	}

	public copiedToClipboard(): string {
		return 'Copied to clipboard';
	}

	public notesHint(): string {
		return 'Add some notable details that could help visitors understand the importance of this tree.';
	}

	public ageLabel(): string {
		return 'Data age';
	}

	public ageHint(): string {
		return 'This value affects searches for missing metrics.';
	}

	public ageYear(): string {
		return '1 year';
	}

	public ageMonth(): string {
		return '1 month';
	}

	public ageWeek(): string {
		return '1 week';
	}

	public age2Days(): string {
		return '2 days';
	}

	public ageDay(): string {
		return '1 day';
	}

	public detailsTitle(name: string): string {
		return `${name} — Details`;
	}

	public treeShortTitle(): string {
		return 'Tree';
	}

	public treeTabsMap(): string {
		return 'Map';
	}

	public treeTabsInfo(): string {
		return 'Info';
	}

	public treeTabsPreview(): string {
		return 'Preview';
	}

	public treeTabsPhotos(): string {
		return 'Photos';
	}

	public treeTabsComments(): string {
		return 'Comments';
	}

	public treeTabsIssues(): string {
		return 'Issues';
	}

	public treeTabsObservations(): string {
		return 'Observations';
	}

	public treeTabsChecks(): string {
		return 'Checks';
	}

	public observationBarkDamage(): string {
		return 'Bark damage';
	}
	public observationDryBranches(): string {
		return 'Dry branches';
	}
	public observationLeaking(): string {
		return 'Leaking';
	}
	public observationRootDamage(): string {
		return 'Root damage';
	}
	public observationOpenRoots(): string {
		return 'Open roots';
	}
	public observationBugHoles(): string {
		return 'Bug holes';
	}

	public observationTopping(): string {
		return 'Topping';
	}
	public observationFungalBodies(): string {
		return 'Fungal bodies';
	}
	public observationVfork(): string {
		return 'V-fork';
	}
	public observationCavities(): string {
		return 'Cavities';
	}
	public observationVines(): string {
		return 'Vines';
	}
	public observationInclined(): string {
		return 'Inclined';
	}
	public observationNests(): string {
		return 'Nests';
	}
	public observationNestingBoxes(): string {
		return 'Nesting boxes';
	}

	public treeTabsChanges(): string {
		return 'History';
	}

	public treeTabsLog(): string {
		return 'Log';
	}

	public propHeight(): string {
		return 'Height';
	}

	public propCanopy(): string {
		return 'Canopy';
	}

	public propTrunk(): string {
		return 'Trunk';
	}

	public propState(): string {
		return 'State';
	}

	public propYear(): string {
		return 'Year';
	}

	public propTotalHeight(): string {
		return 'Total Height';
	}

	public propCrownBase(): string {
		return 'Crown Base';
	}

	public propTrunkGirth(): string {
		return 'Trunk Girth / Diam';
	}

	public propCrownWidth(): string {
		return 'Crown Spread';
	}

	public unitMeters(): string {
		return 'm';
	}

	public unitCentimeters(): string {
		return 'cm';
	}

	public noComments(): string {
		return 'No comments yet.';
	}

	public noPhotos(): string {
		return 'No images uploaded here yet — be the first.';
	}

	public photoReadDenied(): string {
		return 'You do not have permission to view photos.';
	}

	public dropPhotos(): string {
		return 'Drop images here to upload';
	}

	public commentLabel(): string {
		return 'Type your comment:';
	}

	public commentSignIn(): string {
		return 'You need to be authenticated to add comments.';
	}

	public observationSignIn(): string {
		return 'You need to be authenticated to save observations.';
	}

	public commentSubmit(): string {
		return 'Submit comment';
	}

	public commentHint(): string {
		return 'Suggest edits, maintenance or spot recent issues.';
	}

	public commentNoPermission(): string {
		return 'You do not have permission to add comments.';
	}

	public contextReplace(): string {
		return 'Replace tree';
	}

	public contextEditTree(): string {
		return 'Other changes';
	}

	public contextUploadPhotos(): string {
		return 'Upload photos';
	}

	public contextMeasure(): string {
		return 'Measures';
	}

	public contextDead(): string {
		return 'Tree is dead';
	}

	public contextGone(): string {
		return 'Tree is gone';
	}

	public contextMove(): string {
		return 'Move tree';
	}

	public confirm(): string {
		return 'Confirm';
	}

	public distanceLabel(value: string): string {
		return `Distance: ${value}`;
	}

	public moveHint(): string {
		return 'Point to where you think the tree should really be.';
	}

	public contextHeight(): string {
		return 'Update height';
	}

	public contextDiameter(): string {
		return 'Update crown';
	}

	public contextCircumference(): string {
		return 'Update circumference';
	}

	public locationLabel(): string {
		return 'Location';
	}

	public editSave(): string {
		return 'Save changes';
	}

	public editCancel(): string {
		return 'Cancel';
	}

	public editTree(): string {
		return 'Edit tree';
	}

	public mapTitle(): string {
		return 'Map';
	}

	public mapTitleQuery(query: string): string {
		return `Map: ${query}`;
	}

	public helpCircumference(): string {
		return 'https://myga.am/app/measuring-circumference.html';
	}

	public photoTake(): string {
		return 'Take a photo';
	}

	public photoUpload(): string {
		return 'Upload files';
	}

	public photoSelect(): string {
		return 'Select files';
	}

	public photoIntro(): string {
		return 'Please click the camera icon to take all the photos, then upload them.';
	}

	public photoTitle(): string {
		return 'Upload photos';
	}

	public photoExample(): string {
		return 'Example';
	}

	public photoExampleDescription(): string {
		return 'Example image, from another tree.';
	}

	public deleteTreeTitle(): string {
		return 'Delete tree';
	}

	public deleteConfirm(): string {
		return 'Confirm removal';
	}

	public deleteHeader(): string {
		return 'The tree is now gone, is this correct?';
	}

	public deleteUploadHint(): string {
		return 'Please also upload a photo confirming that the tree is gone.';
	}

	public deadTitle(): string {
		return 'Dead tree';
	}

	public deadHeader(): string {
		return 'The tree is completely dead, is this correct?';
	}

	public deadUploadHint(): string {
		return 'Please also upload a photo confirming that the tree is now dead.';
	}

	public deadConfirm(): string {
		return 'Confirm death';
	}

	public measureTitle(): string {
		return 'Measure tree';
	}

	public replaceTitle(): string {
		return 'Replace tree';
	}

	public meters(value: string): string {
		return `${value} m`;
	}

	public centimeters(value: string): string {
		return `${value} cm`;
	}

	public chooseFocus(): string {
		return 'Please choose your focus';
	}

	public enterMapperMode(): string {
		return 'Enter Tree Mapper';
	}

	public enterExplorerMode(): string {
		return 'Enter Tree Explorer';
	}

	public deleteNotification(): string {
		return 'Tree deleted.';
	}

	public noChangeHistory(): string {
		return 'No changes found for this tree.';
	}

	public replaceHint(): string {
		return 'The old tree will be marked as gone, the new one will be added at the exact location. The trees will be linked to track planting history.';
	}

	public photosAdded(): string {
		return 'Finished uploading all photos. They will show shortly.';
	}

	public settingsButton(): string {
		return 'Settings';
	}

	public settingsTitle(): string {
		return 'Settings';
	}

	public rowStepInfo(count: number, step: number): string {
		return `You will add ${count} trees, spaced ${step.toFixed(1)} meters apart.`;
	}

	public rowLength(value: number): string {
		return `Length: ${value.toFixed(1)} m`;
	}

	public addRowIntro(): string {
		return 'Move the map to set the end of the row.';
	}

	public addContinueButton(): string {
		return 'Continue';
	}

	public uploadsTitle(): string {
		return 'Uploads';
	}

	public uploadsDate(): string {
		return 'Date';
	}

	public uploadsStatus(): string {
		return 'Status';
	}

	public uploadsSize(): string {
		return 'Size';
	}

	public settingsKeepAwake(): string {
		return 'Keep screen awake';
	}

	public toastErrorAddingComment(): string {
		return 'Error adding comment.';
	}

	public toastCommentAdded(): string {
		return 'Comment added.';
	}

	public toastLocationDenied(): string {
		return 'Location access denied. Please enable it in your browser settings to use this feature.';
	}

	public toastLocationNotAvailable(): string {
		return 'Այս սարքում տեղորոշումը հասանելի չէ:';
	}

	public toastStorageError(): string {
		return 'Error saving settings. Local storage might be full or disabled.';
	}

	public toastSlowNetwork(): string {
		return 'Your network connection is slow. The app may behave unexpectedly.';
	}

	public shortMonday(): string {
		return 'Mon';
	}

	public shortWednesday(): string {
		return 'Wed';
	}

	public shortFriday(): string {
		return 'Fri';
	}

	public shortSunday(): string {
		return 'Sun';
	}

	public tabTrees(): string {
		return 'Trees';
	}

	public nameLabel(): string {
		return 'Name';
	}

	public rolesLabel(): string {
		return 'Roles';
	}

	public treesAddedLabel(): string {
		return 'Trees added';
	}

	public commentsAddedLabel(): string {
		return 'Comments added';
	}

	public addedByLabel(): string {
		return 'Added by';
	}

	public replacesTreeLabel(): string {
		return 'Replaces tree';
	}

	public replacedByTreeLabel(): string {
		return 'Replaced by tree';
	}

	public userNotFound(): string {
		return 'User not found.';
	}

	public treeNotFound(): string {
		return 'Tree not found.';
	}

	public noPhotosUploaded(): string {
		return 'No photos uploaded yet.';
	}

	public treeNumber(id: string): string {
		return `Tree #${id}`;
	}
}

class RussianLocale extends EnglishLocale {
	public override readonly lang = 'ru';

	public appTitle(): string {
		return 'Карта деревьев';
	}

	public homeTitle(): string {
		return 'Карта деревьев';
	}

	public sideHome(): string {
		return 'Главная';
	}

	public sideSearch(): string {
		return 'Поиск';
	}

	public sideUpdates(): string {
		return 'Обновления';
	}

	public sideSaved(): string {
		return 'Закладки';
	}

	public sideTools(): string {
		return 'Другие инструменты';
	}

	public toolsHeading(): string {
		return 'Дополнительные инструменты';
	}

	public sideProfile(): string {
		return 'Профиль';
	}

	public sideSignIn(): string {
		return 'Войти';
	}

	public addAlertTitle(): string {
		return 'Добавить сигнал';
	}

	public sideAbout(): string {
		return 'О нас';
	}

	public sideData(): string {
		return 'Данные';
	}

	public sideBugs(): string {
		return 'Баги';
	}

	public sidePrivacy(): string {
		return 'Конфиденциальность';
	}

	public sideInstallApp(): string {
		return 'Установить приложение';
	}

	public override sideStatsMessage(count: number): string {
		return `В нашей базе ${count} деревьев.`;
	}

	public searchTitle(): string {
		return 'Поиск';
	}

	public reportTitle(): string {
		return 'Отчёт по улице';
	}

	public override searchPrompt(count?: number): string {
		return count ? `Искать среди ${count.toLocaleString()} деревьев...` : 'Искать деревья...';
	}

	public searchLink(query: string): string {
		return `Искать "${query}" на карте`;
	}

	public searchMissingHeight(): string {
		return 'нет высоты';
	}

	public searchMissingCanopy(): string {
		return 'нет диаметра кроны';
	}

	public searchMissingCircumference(): string {
		return 'нет обхвата ствола';
	}

	public searchMissingObservations(): string {
		return 'нет наблюдений';
	}

	public searchMissingPhotos(): string {
		return 'нет фотографий';
	}

	public updatesNewTitle(): string {
		return 'Новые деревья';
	}

	public savedTitle(): string {
		return 'Деревья в закладках';
	}

	public updatesAdded(): string {
		return 'Новые';
	}

	public updatesIssues(): string {
		return 'Проблемы';
	}

	public updatesIssuesEmpty(): string {
		return 'Открытых проблем нет.';
	}

	public tabPhotos(): string {
		return 'Фотографии';
	}

	public photosLoading(): string {
		return 'Загрузка фотографий...';
	}

	public photosError(): string {
		return 'Ошибка загрузки фотографий.';
	}

	public addressUnknown(): string {
		return 'Адрес не указан';
	}

	public userUnknown(): string {
		return 'Пользователь неизвестен';
	}

	public commentSystem(): string {
		return 'Система';
	}

	public profileTrees(count: number): string {
		return `${count} деревьев`;
	}

	public profilePhotos(count: number): string {
		return `${count} фотографий`;
	}

	public signOut(): string {
		return 'Выйти';
	}

	public signInWithGoogle(): string {
		return 'Войти через Google';
	}

	public profileSignInPrompt(): string {
		return 'Вам нужно залогиниться, чтобы увидеть свой профиль.';
	}

	public addTitle(): string {
		return 'Добавить дерево';
	}

	public addRowTitle(): string {
		return 'Добавить ряд деревьев';
	}

	public addRowStartPoint(): string {
		return 'Начало';
	}

	public addRowEndPoint(): string {
		return 'Конец';
	}

	public setPoint(): string {
		return 'Ок';
	}

	public addConfirmButton(): string {
		return 'Добавить дерево';
	}

	public addButton(): string {
		return 'Добавить';
	}

	public addQuickAddButton(): string {
		return 'Быстро добавить';
	}

	public override waterAddTitle(): string {
		return 'Добавить источник воды';
	}

	public override copyCoordinates(): string {
		return 'Скопировать координаты';
	}

	public override copyId(): string {
		return 'Скопировать идентификатор';
	}

	public override downloadData(): string {
		return 'Скачать данные';
	}

	public override waterAddButton(): string {
		return 'Добавить';
	}

	public override waterTitle(): string {
		return 'Источник воды';
	}

	public override waterMoveTitle(): string {
		return 'Переместить источник воды';
	}

	public override waterMoveButton(): string {
		return 'Переместить';
	}

	public override waterStatus(status: string): string {
		switch (status) {
			case 'operational':
				return 'рабочий';
			case 'dead':
				return 'не работает';
			case 'gone':
				return 'удалён';
			default:
				return status;
		}
	}

	public override waterAddedAt(date: string): string {
		return `Добавлено: ${date}`;
	}

	public override waterNotFound(): string {
		return 'Источник воды не найден.';
	}

	public addCancelButton(): string {
		return 'Отмена';
	}

	public addConfirmLocation(): string {
		return 'Подтвердите координаты';
	}

	public speciesLabel(): string {
		return 'Название вида';
	}

	public streetLabel(): string {
		return 'Улица';
	}

	public speciesPrompt(): string {
		return 'Введите латинское или местное название';
	}

	public speciesHint(): string {
		return 'Укажите латинское название вида или рода дерева.';
	}

	public heightLabel(): string {
		return 'Высота, м';
	}

	public canopyLabel(): string {
		return 'Диаметр кроны, м';
	}

	public circumferenceLabel(): string {
		return 'Обхват ствола, см';
	}

	public circumferenceHint(): string {
		return 'Измеряют на высоте 120-130 см от земли. Если стволов несколько, измерьте самый толстый.';
	}

	public stateLabel(): string {
		return 'Состояние';
	}

	public statusLabel(): string {
		return 'Статус';
	}

	public stateUnknown(): string {
		return 'неизвестно';
	}

	public stateAlive(): string {
		return 'живое';
	}

	public stateError(): string {
		return 'ошибка';
	}

	public stateDead(): string {
		return 'мертвоё';
	}

	public stateGone(): string {
		return 'удалено';
	}

	public stateStump(): string {
		return 'пень';
	}

	public stateReplaced(): string {
		return 'заменено';
	}

	public treeStateBadgeFair(): string {
		return 'Хорошее';
	}

	public treeStateBadgePoor(): string {
		return 'Плохое';
	}

	public treeStateBadgeDead(): string {
		return 'Мёртвое';
	}

	public treeStateBadgeStump(): string {
		return 'Пень';
	}

	public treeStateBadgeGone(): string {
		return 'Удалено';
	}

	public treeStateBadgeReplaced(): string {
		return 'Заменено';
	}

	public actionLike(): string {
		return 'Нравится';
	}

	public actionShare(): string {
		return 'Поделиться';
	}

	public actionOsm(): string {
		return 'OSM';
	}

	public actionEdit(): string {
		return 'Править';
	}

	public actionMove(): string {
		return 'Перенести';
	}

	public actionReplace(): string {
		return 'Заменить';
	}

	public actionMore(): string {
		return 'Другие действия';
	}

	public actionSave(): string {
		return 'Сохранить';
	}

	public metricHeightTitle(): string {
		return 'Общая высота';
	}

	public editSpeciesTitle(): string {
		return 'Изменить вид';
	}

	public editAlertTitle(): string {
		return 'Изменить сигнал';
	}

	public editWaterTitle(): string {
		return 'Изменить водный источник';
	}

	public metricDiameterTitle(): string {
		return 'Размах кроны';
	}

	public metricCircumferenceTitle(): string {
		return 'Обхват ствола';
	}

	public changeHistory(): string {
		return 'История изменений';
	}

	public columnDate(): string {
		return 'Дата';
	}

	public columnValue(): string {
		return 'Значение';
	}

	public columnUser(): string {
		return 'Пользователь';
	}

	public yearLabel(): string {
		return 'Год посадки';
	}

	public notesLabel(): string {
		return 'Заметки';
	}

	public objectIdLabel(): string {
		return 'ID объекта';
	}

	public copiedToClipboard(): string {
		return 'Скопировано в буфер обмена';
	}

	public notesHint(): string {
		return 'Добавьте важные детали об этом дереве, которые помогут людям понять его важность.';
	}

	public ageLabel(): string {
		return 'Возраст данных';
	}

	public ageHint(): string {
		return 'Это значение используется при поиске по высоте, диаметру кроны и другим параметрам.';
	}

	public ageYear(): string {
		return '1 год';
	}

	public ageMonth(): string {
		return '1 месяц';
	}

	public ageWeek(): string {
		return '1 неделя';
	}

	public age2Days(): string {
		return '2 дня';
	}

	public ageDay(): string {
		return '1 день';
	}

	public detailsTitle(name: string): string {
		return `${name} — Подробности`;
	}

	public treeShortTitle(): string {
		return 'Дерево';
	}

	public treeTabsMap(): string {
		return 'Карта';
	}

	public treeTabsInfo(): string {
		return 'Инфо';
	}

	public treeTabsPreview(): string {
		return 'Обзор';
	}

	public treeTabsPhotos(): string {
		return 'Фото';
	}

	public treeTabsComments(): string {
		return 'Комментарии';
	}

	public treeTabsIssues(): string {
		return 'Проблемы';
	}

	public treeTabsObservations(): string {
		return 'Наблюдения';
	}

	public treeTabsChecks(): string {
		return 'Осмотр';
	}

	public observationBarkDamage(): string {
		return 'Повреждение коры';
	}
	public observationDryBranches(): string {
		return 'Сухие ветки';
	}
	public observationLeaking(): string {
		return 'Течёт жидкость';
	}
	public observationRootDamage(): string {
		return 'Повреждение корней';
	}
	public observationOpenRoots(): string {
		return 'Открытые корни';
	}
	public observationBugHoles(): string {
		return 'Отверстия от насекомых';
	}

	public observationTopping(): string {
		return 'Топпинг';
	}
	public observationFungalBodies(): string {
		return 'Грибы (плодовые тела)';
	}
	public observationVfork(): string {
		return 'V-образная развилка';
	}
	public observationCavities(): string {
		return 'Дупла';
	}
	public observationVines(): string {
		return 'Лианы';
	}
	public observationInclined(): string {
		return 'Наклон';
	}
	public observationNests(): string {
		return 'Гнёзда';
	}
	public observationNestingBoxes(): string {
		return 'Скворечники';
	}

	public treeTabsChanges(): string {
		return 'Правки';
	}

	public treeTabsLog(): string {
		return 'Журнал';
	}

	public propHeight(): string {
		return 'Высота';
	}

	public propCanopy(): string {
		return 'Крона';
	}

	public propTrunk(): string {
		return 'Обхват';
	}

	public propState(): string {
		return 'Состояние';
	}

	public propYear(): string {
		return 'Год';
	}

	public propTotalHeight(): string {
		return 'Общая высота';
	}

	public propCrownBase(): string {
		return 'Основание кроны';
	}

	public propTrunkGirth(): string {
		return 'Обхват / диам.';
	}

	public propCrownWidth(): string {
		return 'Размах кроны';
	}

	public unitMeters(): string {
		return 'м';
	}

	public unitCentimeters(): string {
		return 'см';
	}

	public noComments(): string {
		return 'Пока нет комментариев.';
	}

	public noPhotos(): string {
		return 'Здесь пока нет изображений — станьте первым.';
	}

	public photoReadDenied(): string {
		return 'У вас нет прав на просмотр фотографий.';
	}

	public dropPhotos(): string {
		return 'Перетащите изображения сюда, чтобы загрузить';
	}

	public commentLabel(): string {
		return 'Введите комментарий:';
	}

	public commentSignIn(): string {
		return 'Нужно залогиниться, чтобы оставить комментарий.';
	}

	public observationSignIn(): string {
		return 'Нужно залогиниться, чтобы сохранить наблюдения.';
	}

	public commentSubmit(): string {
		return 'Отправить комментарий';
	}

	public commentHint(): string {
		return 'Предложите правки, уход или отметьте недавние проблемы.';
	}

	public commentNoPermission(): string {
		return 'У вас нет прав, чтобы оставлять комментарии.';
	}

	public contextReplace(): string {
		return 'Заменить дерево';
	}

	public contextEditTree(): string {
		return 'Внести другие правки';
	}

	public contextUploadPhotos(): string {
		return 'Добавить фотографии';
	}

	public contextMeasure(): string {
		return 'Замеры';
	}

	public contextDead(): string {
		return 'Дерево засохло';
	}

	public contextGone(): string {
		return 'Дерево убрано';
	}

	public editTitle(): string {
		return 'Редактор дерева';
	}

	public locationLabel(): string {
		return 'Координаты';
	}

	public editSave(): string {
		return 'Сохранить изменения';
	}

	public editCancel(): string {
		return 'Отмена';
	}

	public editTree(): string {
		return 'Изменить дерево';
	}

	public mapTitle(): string {
		return 'Карта';
	}

	public mapTitleQuery(query: string): string {
		return `Карта: ${query}`;
	}

	public helpCircumference(): string {
		return 'https://myga.am/ru/app/measuring-circumference.html';
	}

	public photoTake(): string {
		return 'Сделать фото';
	}

	public photoUpload(): string {
		return 'Загрузить файлы';
	}

	public photoSelect(): string {
		return 'Выбрать файлы';
	}

	public photoIntro(): string {
		return 'Используй значок камеры, чтобы сделать нужные фотографии, потом загрузи их.';
	}

	public photoTitle(): string {
		return 'Загрузка фотографий';
	}

	public photoExample(): string {
		return 'Пример';
	}

	public photoExampleDescription(): string {
		return 'Пример изображения с другого дерева.';
	}

	public measureTitle(): string {
		return 'Замер дерева';
	}

	public replaceTitle(): string {
		return 'Замена дерева';
	}

	public meters(value: string): string {
		return `${value} м`;
	}

	public centimeters(value: string): string {
		return `${value} см`;
	}

	public chooseFocus(): string {
		return 'Выберите фокус';
	}

	public enterMapperMode(): string {
		return 'Войти в режим маппера';
	}

	public enterExplorerMode(): string {
		return 'Войти в режим исследователя';
	}

	public deleteTreeTitle(): string {
		return 'Удалить дерево';
	}

	public deleteHeader(): string {
		return 'Это дерево было удалено, всё верно?';
	}

	public deleteConfirm(): string {
		return 'Подтвердить удаление';
	}

	public deleteNotification(): string {
		return 'Дерево удалено';
	}

	public addressLabel(): string {
		return 'Адрес';
	}

	public deleteUploadHint(): string {
		return 'Пожалуйста, также загрузите фото, подтверждающее, что дерево убрано.';
	}

	public deadTitle(): string {
		return 'Мёртвое дерево';
	}

	public deadHeader(): string {
		return 'Это дерево мёртвое, всё верно?';
	}

	public deadUploadHint(): string {
		return 'Пожалуйста, также загрузите фото, подтверждающее, что дерево засохло.';
	}

	public deadConfirm(): string {
		return 'Подтвердить';
	}

	public contextHeight(): string {
		return 'Обновить высоту';
	}

	public contextDiameter(): string {
		return 'Обновить крону';
	}

	public contextCircumference(): string {
		return 'Обновить обхват ствола';
	}

	public noChangeHistory(): string {
		return 'Нет изменений для этого дерева.';
	}

	public contextMove(): string {
		return 'Переместить дерево';
	}

	public override confirm(): string {
		return 'Подтвердить';
	}

	public override distanceLabel(value: string): string {
		return `Расстояние: ${value}`;
	}

	public override moveHint(): string {
		return 'Укажите, где, по вашему мнению, должно находиться дерево.';
	}

	public replaceHint(): string {
		return 'Старое дерево будет помечено как удалённое, новое будет добавлено в том же месте. Деревья будут связаны, чтобы отслеживать историю посадки.';
	}

	public photosAdded(): string {
		return 'Загрузка завершена. Фотографии скоро появятся.';
	}

	public settingsButton(): string {
		return 'Настройки';
	}

	public settingsTitle(): string {
		return 'Настройки';
	}

	public rowSizeLabel(): string {
		return 'Количество деревьев';
	}

	public rowStepInfo(count: number, step: number): string {
		return `Добавим ${count} деревьев, с шагом ${step.toFixed(1)} метров.`;
	}

	public addRowConfirmButton(count: number): string {
		return `Добавить ${count} деревьев`;
	}

	public rowLength(value: number): string {
		return `Длина: ${value.toFixed(1)} м`;
	}

	public addContinueButton(): string {
		return 'Продолжить';
	}

	public addRowIntro(): string {
		return 'Двигай карту чтобы указать конец ряда.';
	}

	public uploadsTitle(): string {
		return 'Загрузки';
	}

	public uploadsDate(): string {
		return 'Дата';
	}

	public uploadsStatus(): string {
		return 'Статус';
	}

	public uploadsSize(): string {
		return 'Размер';
	}

	public settingsKeepAwake(): string {
		return 'Не выключать экран';
	}

	public toastErrorAddingComment(): string {
		return 'Ошибка добавления комментария.';
	}

	public toastCommentAdded(): string {
		return 'Комментарий добавлен.';
	}

	public toastLocationDenied(): string {
		return 'Доступ к местоположению запрещен. Пожалуйста, включите его в настройках браузера.';
	}

	public toastLocationNotAvailable(): string {
		return 'Геолокация недоступна на этом устройстве.';
	}

	public override toastStorageError(): string {
		return 'Ошибка сохранения настроек. Возможно, хранилище переполнено или отключено.';
	}

	public toastSlowNetwork(): string {
		return 'Медленное подключение к сети. Приложение может работать некорректно.';
	}

	public shortMonday(): string {
		return 'Пн';
	}

	public shortWednesday(): string {
		return 'Ср';
	}

	public shortFriday(): string {
		return 'Пт';
	}

	public shortSunday(): string {
		return 'Вс';
	}

	public tabTrees(): string {
		return 'Деревья';
	}

	public nameLabel(): string {
		return 'Имя';
	}

	public rolesLabel(): string {
		return 'Роли';
	}

	public treesAddedLabel(): string {
		return 'Добавлено деревьев';
	}

	public commentsAddedLabel(): string {
		return 'Добавлено комментариев';
	}

	public addedByLabel(): string {
		return 'Добавлено';
	}

	public replacesTreeLabel(): string {
		return 'Заменяет дерево';
	}

	public replacedByTreeLabel(): string {
		return 'Заменено деревом';
	}

	public userNotFound(): string {
		return 'Пользователь не найден.';
	}

	public treeNotFound(): string {
		return 'Дерево не найдено.';
	}

	public noPhotosUploaded(): string {
		return 'Фотографии ещё не загружены.';
	}

	public treeNumber(id: string): string {
		return `Дерево #${id}`;
	}
}

class ArmenianLocale extends EnglishLocale {
	public override readonly lang = 'hy';

	public appTitle(): string {
		return 'Ծառերի քարտեզ';
	}

	public homeTitle(): string {
		return 'Ծառերի քարտեզ';
	}

	public sideHome(): string {
		return 'Գլխավոր';
	}

	public sideSearch(): string {
		return 'Որոնել';
	}

	public sideUpdates(): string {
		return 'Վերջին թարմացումներ';
	}

	public sideSaved(): string {
		return 'Էջանիշեր';
	}

	public sideTools(): string {
		return 'Այլ գործիքներ';
	}

	public toolsHeading(): string {
		return 'Լրացուցիչ գործիքներ';
	}

	public sideProfile(): string {
		return 'Պրոֆիլ';
	}

	public sideSignIn(): string {
		return 'Մուտք գործել';
	}

	public addAlertTitle(): string {
		return 'Ավելացնել ահազանգ';
	}

	public sideAbout(): string {
		return 'Այս ծրագրի մասին';
	}

	public sideData(): string {
		return 'Տվյալներ';
	}

	public sidePrivacy(): string {
		return 'Գաղտնիություն';
	}

	public sideInstallApp(): string {
		return 'Տեղադրել հավելվածը';
	}

	public override sideStatsMessage(count: number): string {
		return `Մեր տվյալների բազայում կա ${count} ծառ:`;
	}

	public searchTitle(): string {
		return 'Որոնել';
	}

	public override searchPrompt(count?: number): string {
		return count ? `Որոնել ${count.toLocaleString()} ծառերի մեջ...` : 'Գտնել ծառեր...';
	}

	public searchLink(query: string): string {
		return `Որոնել քարտեզում "${query}"`;
	}

	public searchMissingHeight(): string {
		return 'բարձրությունը բացակայում է';
	}

	public searchMissingCanopy(): string {
		return 'հովանու տրամագիծը բացակայում է';
	}

	public searchMissingCircumference(): string {
		return 'բնի շրջագիծը բացակայում է';
	}

	public searchMissingObservations(): string {
		return 'դիտարկումները բացակայում են';
	}

	public searchMissingPhotos(): string {
		return 'լուսանկարները բացակայում են';
	}

	public updatesNewTitle(): string {
		return 'Նոր ծառեր';
	}

	public savedTitle(): string {
		return 'Էջանիշված ծառեր';
	}

	public updatesAdded(): string {
		return 'Ավելացված';
	}

	public updatesIssues(): string {
		return 'Խնդիրներ';
	}

	public updatesIssuesEmpty(): string {
		return 'Բաց խնդիրներ չկան։';
	}

	public tabPhotos(): string {
		return 'Լուսանկարներ';
	}

	public photosLoading(): string {
		return 'Լուսանկարները բեռնվում են...';
	}

	public photosError(): string {
		return 'Լուսանկարները բեռնելու սխալ։';
	}

	public addressUnknown(): string {
		return 'Անհայտ հասցե';
	}

	public userUnknown(): string {
		return 'Անհայտ օգտատեր';
	}

	public commentSystem(): string {
		return 'Համակարգ';
	}

	public profileTrees(count: number): string {
		return `${count} ծառ`;
	}

	public profilePhotos(count: number): string {
		return `${count} լուսանկար`;
	}

	public signOut(): string {
		return 'Ելք';
	}

	public signInWithGoogle(): string {
		return 'Մուտք գործել Google-ով';
	}

	public profileSignInPrompt(): string {
		return 'Դուք պետք է մուտք գործեք Ձեր պրոֆիլին հասնաելիություն ստանալու համար:';
	}

	public addTitle(): string {
		return 'Ավելացնել ծառ';
	}

	public addRowTitle(): string {
		return 'Ավելացնել ծառերի շարք';
	}

	public addRowStartPoint(): string {
		return 'Սկիզբ';
	}

	public addRowEndPoint(): string {
		return 'Վերջ';
	}

	public setPoint(): string {
		return 'Նշել';
	}

	public addConfirmButton(): string {
		return 'Ավելացնել ծառ';
	}

	public addButton(): string {
		return 'Ավելացնել';
	}

	public addQuickAddButton(): string {
		return 'Արագ ավելացնել';
	}

	public override waterAddTitle(): string {
		return 'Ավելացնել ջրի աղբյուր';
	}

	public override copyCoordinates(): string {
		return 'Պատճենել կոորդինատները';
	}

	public override copyId(): string {
		return 'Պատճենել նույնացուցիչը';
	}

	public override downloadData(): string {
		return 'Ներբեռնել տվյալները';
	}

	public override waterAddButton(): string {
		return 'Ավելացնել';
	}

	public override waterTitle(): string {
		return 'Ջրի աղբյուր';
	}

	public override waterMoveTitle(): string {
		return 'Տեղափոխել ջրի աղբյուրը';
	}

	public override waterMoveButton(): string {
		return 'Տեղափոխել';
	}

	public override waterStatus(status: string): string {
		switch (status) {
			case 'operational':
				return 'աշխատող';
			case 'dead':
				return 'չի աշխատում';
			case 'gone':
				return 'հեռացված';
			default:
				return status;
		}
	}

	public override waterAddedAt(date: string): string {
		return `Ավելացված: ${date}`;
	}

	public override waterNotFound(): string {
		return 'Ջրի աղբյուրը չի գտնվել։';
	}

	public addCancelButton(): string {
		return 'Չեղարկել';
	}

	public addConfirmLocation(): string {
		return 'Հաստատել տեղադրությունը';
	}

	public editTitle(): string {
		return 'Խմբագրել ծառը';
	}

	public speciesLabel(): string {
		return 'Տեսակ';
	}

	public streetLabel(): string {
		return 'Փողոց';
	}

	public speciesPrompt(): string {
		return 'Մուտքագրեք լատիներեն կամ հայերեն անուն';
	}

	public speciesHint(): string {
		return 'Մուտքագրեք ծառի լատիներեն սեռը:';
	}

	public heightLabel(): string {
		return 'Բարձրություն, մ';
	}

	public canopyLabel(): string {
		return 'Հովանի տրամագիծ, մ';
	}

	public circumferenceLabel(): string {
		return 'Բնի շրջագիծ, սմ';
	}

	public circumferenceHint(): string {
		return 'Չափել կրծքավանդակի մակարդակով, այսինքն՝ 120 սմ հողից: Եթե կան մի քանի բներ, չափեք ամենահաստը:';
	}

	public stateLabel(): string {
		return 'Վիճակը';
	}

	public statusLabel(): string {
		return 'Կարգավիճակ';
	}

	public stateUnknown(): string {
		return 'անհայտ';
	}

	public stateAlive(): string {
		return 'կենդանի';
	}

	public stateError(): string {
		return 'սխալ';
	}

	public stateDead(): string {
		return 'չորացած';
	}

	public stateGone(): string {
		return 'բացակայում է';
	}

	public stateStump(): string {
		return 'կոճղ';
	}

	public stateReplaced(): string {
		return 'Փոխարինված';
	}

	public treeStateBadgeFair(): string {
		return 'Լավ';
	}

	public treeStateBadgePoor(): string {
		return 'Վատ';
	}

	public treeStateBadgeDead(): string {
		return 'Չորացած';
	}

	public treeStateBadgeStump(): string {
		return 'Կոճղ';
	}

	public treeStateBadgeGone(): string {
		return 'Բացակայում է';
	}

	public treeStateBadgeReplaced(): string {
		return 'Փոխարինված';
	}

	public actionLike(): string {
		return 'Հավանել';
	}

	public actionShare(): string {
		return 'Կիսվել';
	}

	public actionOsm(): string {
		return 'OSM';
	}

	public actionEdit(): string {
		return 'Խմբագրել';
	}

	public actionMove(): string {
		return 'Տեղափոխել';
	}

	public actionReplace(): string {
		return 'Փոխարինել';
	}

	public actionMore(): string {
		return 'Այլ գործողություններ';
	}

	public actionSave(): string {
		return 'Պահպանել';
	}

	public metricHeightTitle(): string {
		return 'Ընդհանուր բարձրություն';
	}

	public editSpeciesTitle(): string {
		return 'Խմբագրել տեսակը';
	}

	public editAlertTitle(): string {
		return 'Խմբագրել ահազանգը';
	}

	public editWaterTitle(): string {
		return 'Խմբագրել ջրի աղբյուրը';
	}

	public metricDiameterTitle(): string {
		return 'Սաղարթի բացվածք';
	}

	public metricCircumferenceTitle(): string {
		return 'Բնի շրջագիծ';
	}

	public changeHistory(): string {
		return 'Փոփոխությունների պատմություն';
	}

	public columnDate(): string {
		return 'Ամսաթիվ';
	}

	public columnValue(): string {
		return 'Արժեք';
	}

	public columnUser(): string {
		return 'Օգտատեր';
	}

	public yearLabel(): string {
		return 'Տնկման տարի';
	}

	public notesLabel(): string {
		return 'Նկարագրություն';
	}

	public objectIdLabel(): string {
		return 'Օբյեկտի ID';
	}

	public copiedToClipboard(): string {
		return 'Պատճենվել է';
	}

	public notesHint(): string {
		return 'Ավելացրեք որոշ նշանակալի մանրամասներ, որոնք կարող են օգնել այցելուներին հասկանալ այս ծառի կարևորությունը:';
	}

	public ageLabel(): string {
		return 'Տվյալների հնություն';
	}

	public ageHint(): string {
		return 'Այս արժեքն ազդում է բացակայող չափումների որոնման վրա:';
	}

	public ageYear(): string {
		return '1 տարի';
	}

	public ageMonth(): string {
		return '1 ամիս';
	}

	public ageWeek(): string {
		return '1 շաբաթ';
	}

	public age2Days(): string {
		return '2 օր';
	}

	public ageDay(): string {
		return '1 օր';
	}

	public detailsTitle(name: string): string {
		return `${name} — Մանրամասներ`;
	}

	public treeShortTitle(): string {
		return 'Ծառ';
	}

	public treeTabsMap(): string {
		return 'Քարտեզ';
	}

	public treeTabsInfo(): string {
		return 'Տեղեկ.';
	}

	public treeTabsPreview(): string {
		return 'Նախադիտում';
	}

	public treeTabsPhotos(): string {
		return 'Ֆոտո';
	}

	public treeTabsComments(): string {
		return 'Մեկնաբանություններ';
	}

	public treeTabsIssues(): string {
		return 'Խնդիրներ';
	}

	public treeTabsObservations(): string {
		return 'Դիտարկումներ';
	}

	public treeTabsChecks(): string {
		return 'Ստուգում';
	}

	public observationBarkDamage(): string {
		return 'Կեղևի վնասվածք';
	}
	public observationDryBranches(): string {
		return 'Չոր ճյուղեր';
	}
	public observationLeaking(): string {
		return 'Հյութահոսություն';
	}
	public observationRootDamage(): string {
		return 'Արմատների վնասվածք';
	}
	public observationOpenRoots(): string {
		return 'Բաց արմատներ';
	}
	public observationBugHoles(): string {
		return 'Միջատների անցքեր';
	}

	public observationTopping(): string {
		return 'Գագատահատում';
	}
	public observationFungalBodies(): string {
		return 'Սնկեր';
	}
	public observationVfork(): string {
		return 'V-աձև ճյուղավորում';
	}
	public observationCavities(): string {
		return 'Փչակներ';
	}
	public observationVines(): string {
		return 'Մագլցող բույսեր';
	}
	public observationInclined(): string {
		return 'Թեքված';
	}
	public observationNests(): string {
		return 'Բներ';
	}
	public observationNestingBoxes(): string {
		return 'Թռչնաբներ';
	}

	public treeTabsChanges(): string {
		return 'Պատմություն';
	}

	public treeTabsLog(): string {
		return 'Մատյան';
	}

	public propHeight(): string {
		return 'Բարձրություն';
	}

	public propCanopy(): string {
		return 'Հովանի';
	}

	public propTrunk(): string {
		return 'Բուն';
	}

	public propState(): string {
		return 'Վիճակ';
	}

	public propYear(): string {
		return 'Տարի';
	}

	public propTotalHeight(): string {
		return 'Ընդհանուր բարձրություն';
	}

	public propCrownBase(): string {
		return 'Սաղարթի հիմք';
	}

	public propTrunkGirth(): string {
		return 'Բնի շրջ. / տրամ.';
	}

	public propCrownWidth(): string {
		return 'Սաղարթի բացվածք';
	}

	public unitMeters(): string {
		return 'մ';
	}

	public unitCentimeters(): string {
		return 'սմ';
	}

	public noComments(): string {
		return 'Դեռևս մեկնաբանություններ չկան:';
	}

	public noPhotos(): string {
		return 'Այստեղ դեռ պատկերներ չկան. եղեք առաջինը:';
	}

	public photoReadDenied(): string {
		return 'Դուք չունեք պատկերները դիտելու թույլտվություն:';
	}

	public dropPhotos(): string {
		return 'Վերբեռնելու համար պատկերները գցեք այստեղ';
	}

	public commentLabel(): string {
		return 'Մուտքագրեք ձեր մեկնաբանությունը:';
	}

	public commentSignIn(): string {
		return 'Մեկնաբանություններ ավելացնելու համար անհրաժեշտ է վավերացում:';
	}

	public observationSignIn(): string {
		return 'Դիտարկումները պահպանելու համար անհրաժեշտ է վավերացում:';
	}

	public commentSubmit(): string {
		return 'Հաստատել մեկնաբանությունը';
	}

	public commentHint(): string {
		return 'Առաջարկեք խմբագրումներ, խնամք կամ նշեք վերջին խնդիրները:';
	}

	public commentNoPermission(): string {
		return 'Դուք չունեք մեկնաբանություններ ավելացնելու թույլտվություն:';
	}

	public contextEditTree(): string {
		return 'Խմբագրել այս ծառը';
	}

	public contextUploadPhotos(): string {
		return 'Վերբեռնել լուսանկարներ';
	}

	public contextMeasure(): string {
		return 'Չափումներ';
	}

	public contextMove(): string {
		return 'Տեղափոխել ծառը';
	}

	public override confirm(): string {
		return 'Հաստատել';
	}

	public override distanceLabel(value: string): string {
		return `Հեռավորությունը: ${value}`;
	}

	public locationLabel(): string {
		return 'Տեղադրություն';
	}

	public editSave(): string {
		return 'Պահպանել փոփոխությունները';
	}

	public editCancel(): string {
		return 'Չեղարկել';
	}

	public editTree(): string {
		return 'Խմբագրել ծառը';
	}

	public mapTitle(): string {
		return 'Քարտեզ';
	}

	public mapTitleQuery(query: string): string {
		return `Քարտեզ: ${query}`;
	}

	public helpCircumference(): string {
		return 'https://myga.am/app/measuring-circumference.html';
	}

	public photoTake(): string {
		return 'Լուսանկարել';
	}

	public photoUpload(): string {
		return 'Վերբեռնել ֆայլեր';
	}

	public photoSelect(): string {
		return 'Ընտրել ֆայլեր';
	}

	public photoIntro(): string {
		return 'Խնդրում ենք սեղմել տեսախցիկի պատկերակին, նկարեք բոլոր լուսանկարները, այնուհետև վերբեռնեք դրանք։';
	}

	public photoTitle(): string {
		return 'Վերբեռնել լուսանկարներ';
	}

	public photoExample(): string {
		return 'Օրինակ';
	}

	public photoExampleDescription(): string {
		return 'Օրինակ պատկեր՝ մեկ այլ ծառից։';
	}

	public measureTitle(): string {
		return 'Չափել ծառը';
	}

	public meters(value: string): string {
		return `${value} մ`;
	}

	public centimeters(value: string): string {
		return `${value} սմ`;
	}

	public settingsButton(): string {
		return 'Կարգեր';
	}

	public settingsTitle(): string {
		return 'Կարգավորումներ';
	}

	public rowSizeLabel(): string {
		return 'Ծառերի քանակը';
	}

	public rowStepInfo(count: number, step: number): string {
		return `Դուք կտնկեք ${count} ծառ՝ ${step.toFixed(1)} մետր միջակայքով։`;
	}

	public addRowConfirmButton(count: number): string {
		return `Ավելացնել ${count} ծառ`;
	}

	public rowLength(value: number): string {
		return `Երկարություն: ${value.toFixed(1)} ն`;
	}

	public addContinueButton(): string {
		return 'Շարունակել';
	}

	public addRowIntro(): string {
		return 'Տեղաշարժե՛ք քարտեզը՝ շարքի վերջը նշելու համար։';
	}

	public uploadsTitle(): string {
		return 'Վերբեռնումներ';
	}

	public uploadsDate(): string {
		return 'Ամսաթիվ';
	}

	public uploadsStatus(): string {
		return 'Կարգավիճակ';
	}

	public uploadsSize(): string {
		return 'Չափ';
	}

	public settingsKeepAwake(): string {
		return 'Էկրանը բաց պահել';
	}

	public toastErrorAddingComment(): string {
		return 'Մեկնաբանություն ավելացնելու սխալ:';
	}

	public toastCommentAdded(): string {
		return 'Մեկնաբանությունը ավելացված է:';
	}

	public toastLocationDenied(): string {
		return 'Տեղադրության հասանելիությունը մերժված է: Խնդրում ենք միացնել այն ձեր բրաուզերի կարգավորումներում:';
	}

	public toastLocationNotAvailable(): string {
		return 'Այս սարքում տեղորոշումը հասանելի չէ:';
	}

	public toastLocationStarted(): string {
		return 'Տեղադրության հետևումը սկսված է:';
	}

	public override toastStorageError(): string {
		return 'Կարգավորումները պահպանելու սխալ: Տեղական պահեստը կարող է լիքը լինել կամ անջատված:';
	}

	public toastSlowNetwork(): string {
		return 'Ցանցային կապը դանդաղ է: Հավելվածը կարող է սխալ աշխատել:';
	}

	public nameLabel(): string {
		return 'Անուն';
	}

	public rolesLabel(): string {
		return 'Դերեր';
	}

	public treesAddedLabel(): string {
		return 'Ավելացված ծառեր';
	}

	public commentsAddedLabel(): string {
		return 'Ավելացված մեկնաբանություններ';
	}

	public addedByLabel(): string {
		return 'Ավելացրել է';
	}

	public replacesTreeLabel(): string {
		return 'Փոխարինում է ծառը';
	}

	public replacedByTreeLabel(): string {
		return 'Փոխարինվել է ծառով';
	}

	public userNotFound(): string {
		return 'Օգտատերը չի գտնվել։';
	}

	public treeNotFound(): string {
		return 'Ծառը չի գտնվել։';
	}

	public noPhotosUploaded(): string {
		return 'Լուսանկարներ դեռ չեն վերբեռնվել։';
	}

	public treeNumber(id: string): string {
		return `Ծառ #${id}`;
	}
}

type LangList<T> = {
	[key in LangCode]: T;
};

const reactiveLocale = <T extends object>(select: () => T): T =>
	new Proxy({} as T, {
		get(_target, property) {
			const source = select();
			const value = Reflect.get(source, property);

			return typeof value === 'function' ? value.bind(source) : value;
		}
	});

export const getLanguageCode = (): LangCode => languageStore.code;

export const localize = <T extends object>(args: LangList<T>): T =>
	reactiveLocale(() => args[languageStore.code]);

const locales: LangList<EnglishLocale> = {
	en: new EnglishLocale(),
	ru: new RussianLocale(),
	hy: new ArmenianLocale()
};

export const locale = reactiveLocale(() => locales[languageStore.code]);
