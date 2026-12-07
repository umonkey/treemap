import { localize } from '$lib/locale';

interface StringList {
	title: () => string;
	heading: () => string;
	intro: () => string;
	signInPrompt: () => string;
	nameLabel: () => string;
	namePlaceholder: () => string;
	create: () => string;
	creating: () => string;
	createdHeading: () => string;
	endpointLabel: () => string;
	createdWarning: () => string;
	copy: () => string;
	copied: () => string;
	dismiss: () => string;
	tokensHeading: () => string;
	nameColumn: () => string;
	hintColumn: () => string;
	createdColumn: () => string;
	lastUsedColumn: () => string;
	requestCountColumn: () => string;
	statusColumn: () => string;
	active: () => string;
	expired: () => string;
	never: () => string;
	delete: () => string;
	deleting: () => string;
	errorLoad: (description: string) => string;
	errorCreate: (description: string) => string;
	errorDelete: (description: string) => string;
}

class English implements StringList {
	title = () => 'Remote MCP Server';
	heading = () => 'Remote MCP Server';
	intro = () => 'Use your favourite AI agent to work with the map quicker.';
	signInPrompt = () => 'Sign in to create and manage personal access tokens for the MCP server.';
	nameLabel = () => 'Create a token';
	namePlaceholder = () => 'Token name, e.g. OpenCode';
	create = () => 'Create token';
	creating = () => 'Creating...';
	createdHeading = () => 'Your new token';
	endpointLabel = () => 'MCP endpoint URL';
	createdWarning = () =>
		'Copy this token now. It will not be shown again after you dismiss this message.';
	copy = () => 'Copy';
	copied = () => 'Copied';
	dismiss = () => 'Dismiss';
	tokensHeading = () => 'Your tokens';
	nameColumn = () => 'Name';
	hintColumn = () => 'Token';
	createdColumn = () => 'Created';
	lastUsedColumn = () => 'Last used';
	requestCountColumn = () => 'Requests';
	statusColumn = () => 'Status';
	active = () => 'Active';
	expired = () => 'Expired';
	never = () => 'Never';
	delete = () => 'Delete';
	deleting = () => 'Deleting...';
	errorLoad = (description: string) => `Could not load tokens: ${description}`;
	errorCreate = (description: string) => `Could not create the token: ${description}`;
	errorDelete = (description: string) => `Could not delete the token: ${description}`;
}

class Russian extends English {
	title = () => 'Удалённый MCP-сервер';
	heading = () => 'Удалённый MCP-сервер';
	intro = () => 'Используйте любимого ИИ-агента, чтобы работать с картой быстрее.';
	signInPrompt = () =>
		'Войдите, чтобы создавать персональные токены доступа к MCP-серверу и управлять ими.';
	nameLabel = () => 'Создать токен';
	namePlaceholder = () => 'Название токена, например OpenCode';
	create = () => 'Создать токен';
	creating = () => 'Создание...';
	createdHeading = () => 'Ваш новый токен';
	endpointLabel = () => 'Адрес MCP-сервера';
	createdWarning = () =>
		'Скопируйте токен сейчас. После закрытия этого сообщения он больше не будет показан.';
	copy = () => 'Копировать';
	copied = () => 'Скопировано';
	dismiss = () => 'Закрыть';
	tokensHeading = () => 'Ваши токены';
	nameColumn = () => 'Название';
	hintColumn = () => 'Токен';
	createdColumn = () => 'Создан';
	lastUsedColumn = () => 'Последнее использование';
	requestCountColumn = () => 'Запросы';
	statusColumn = () => 'Статус';
	active = () => 'Активен';
	expired = () => 'Истёк';
	never = () => 'Никогда';
	delete = () => 'Удалить';
	deleting = () => 'Удаление...';
	errorLoad = (description: string) => `Не удалось загрузить токены: ${description}`;
	errorCreate = (description: string) => `Не удалось создать токен: ${description}`;
	errorDelete = (description: string) => `Не удалось удалить токен: ${description}`;
}

class Armenian extends English {
	title = () => 'Հեռավոր MCP սերվեր';
	heading = () => 'Հեռավոր MCP սերվեր';
	intro = () => 'Օգտագործեք ձեր նախընտրած ԱԲ գործակալը՝ քարտեզի հետ ավելի արագ աշխատելու համար։';
	signInPrompt = () =>
		'Մուտք գործեք՝ MCP սերվերի անհատական մուտքի տոկեններ ստեղծելու և կառավարելու համար։';
	nameLabel = () => 'Ստեղծել տոկեն';
	namePlaceholder = () => 'Տոկենի անուն, օրինակ՝ OpenCode';
	create = () => 'Ստեղծել տոկեն';
	creating = () => 'Ստեղծվում է...';
	createdHeading = () => 'Ձեր նոր տոկենը';
	endpointLabel = () => 'MCP սերվերի հասցե';
	createdWarning = () =>
		'Պատճենեք տոկենը հիմա։ Այս հաղորդագրությունը փակելուց հետո այն այլևս չի ցուցադրվի։';
	copy = () => 'Պատճենել';
	copied = () => 'Պատճենվեց';
	dismiss = () => 'Փակել';
	tokensHeading = () => 'Ձեր տոկենները';
	nameColumn = () => 'Անուն';
	hintColumn = () => 'Տոկեն';
	createdColumn = () => 'Ստեղծվել է';
	lastUsedColumn = () => 'Վերջին օգտագործում';
	requestCountColumn = () => 'Հարցումներ';
	statusColumn = () => 'Կարգավիճակ';
	active = () => 'Ակտիվ';
	expired = () => 'Ժամկետանց';
	never = () => 'Երբեք';
	delete = () => 'Ջնջել';
	deleting = () => 'Ջնջվում է...';
	errorLoad = (description: string) => `Չհաջողվեց բեռնել տոկենները. ${description}`;
	errorCreate = (description: string) => `Չհաջողվեց ստեղծել տոկենը. ${description}`;
	errorDelete = (description: string) => `Չհաջողվեց ջնջել տոկենը. ${description}`;
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
