import { localize } from '$lib/locale';

interface StringList {
	title: () => string;
	loading: () => string;
	errorLoading: (description: string) => string;
	nameColumn: () => string;
	rolesColumn: () => string;
	inviteHeading: () => string;
	emailLabel: () => string;
	emailPlaceholder: () => string;
	nameLabel: () => string;
	namePlaceholder: () => string;
	roleLabel: () => string;
	roleViewer: () => string;
	roleUser: () => string;
	roleEditor: () => string;
	roleAdmin: () => string;
	inviteSubmit: () => string;
	inviting: () => string;
	emailRequired: () => string;
}

class English implements StringList {
	title = () => 'User List';
	loading = () => 'Loading...';
	errorLoading = (description: string) => `Error loading users: ${description}`;
	nameColumn = () => 'Name';
	rolesColumn = () => 'Roles';
	inviteHeading = () => 'Add User';
	emailLabel = () => 'Email';
	emailPlaceholder = () => 'user@example.com';
	nameLabel = () => 'Name (optional)';
	namePlaceholder = () => 'Display name';
	roleLabel = () => 'Role';
	roleViewer = () => 'Viewer';
	roleUser = () => 'User';
	roleEditor = () => 'Editor';
	roleAdmin = () => 'Admin';
	inviteSubmit = () => 'Add User';
	inviting = () => 'Adding...';
	emailRequired = () => 'Email is required.';
}

class Russian extends English {
	title = () => 'Список пользователей';
	loading = () => 'Загрузка...';
	errorLoading = (description: string) => `Ошибка загрузки пользователей: ${description}`;
	nameColumn = () => 'Имя';
	rolesColumn = () => 'Роли';
	inviteHeading = () => 'Добавить пользователя';
	emailLabel = () => 'Email';
	emailPlaceholder = () => 'user@example.com';
	nameLabel = () => 'Имя (необязательно)';
	namePlaceholder = () => 'Отображаемое имя';
	roleLabel = () => 'Роль';
	roleViewer = () => 'Наблюдатель';
	roleUser = () => 'Пользователь';
	roleEditor = () => 'Редактор';
	roleAdmin = () => 'Администратор';
	inviteSubmit = () => 'Добавить';
	inviting = () => 'Добавление...';
	emailRequired = () => 'Необходимо указать email.';
}

class Armenian extends English {
	title = () => 'Օգտատերերի ցանկ';
	loading = () => 'Բեռնվում է...';
	errorLoading = (description: string) => `Օգտատերերին բեռնելու սխալ․ ${description}`;
	nameColumn = () => 'Անուն';
	rolesColumn = () => 'Դերեր';
	inviteHeading = () => 'Ավելացնել օգտատեր';
	emailLabel = () => 'Էլ․ փոստ';
	emailPlaceholder = () => 'user@example.com';
	nameLabel = () => 'Անուն (ոչ պարտադիր)';
	namePlaceholder = () => 'Անուն';
	roleLabel = () => 'Դեր';
	roleViewer = () => 'Դիտորդ';
	roleUser = () => 'Օգտատեր';
	roleEditor = () => 'Խմբագիր';
	roleAdmin = () => 'Ադմինիստրատոր';
	inviteSubmit = () => 'Ավելացնել';
	inviting = () => 'Ավելացվում է...';
	emailRequired = () => 'Էլ․ փոստը պարտադիր է։';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
