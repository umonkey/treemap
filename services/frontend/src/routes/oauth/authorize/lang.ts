import { localize } from '$lib/locale';

interface StringList {
	title: () => string;
	heading: () => string;
	signInPrompt: (host: string) => string;
	consentPrompt: (host: string) => string;
	signedInAs: (name: string) => string;
	clientLabel: () => string;
	redirectUriLabel: () => string;
	scopeLabel: () => string;
	permissionsNote: () => string;
	approveButton: () => string;
	approvingButton: () => string;
	denyButton: () => string;
	invalidRequest: () => string;
	deniedError: () => string;
	approveFailed: (message: string) => string;
}

class English implements StringList {
	title = () => 'Authorize MCP Access';
	heading = () => 'Authorize MCP Access';
	signInPrompt = (host: string) => `Sign in to authorize MCP access for ${host}.`;
	consentPrompt = (host: string) => `An MCP client is requesting read-only access to ${host}.`;
	signedInAs = (name: string) => `Signed in as ${name}`;
	clientLabel = () => 'Client';
	redirectUriLabel = () => 'Redirect URI';
	scopeLabel = () => 'Scope';
	permissionsNote = () =>
		'This grants read-only access to trees, streets, and alerts on this instance.';
	approveButton = () => 'Approve';
	approvingButton = () => 'Approving...';
	denyButton = () => 'Deny';
	invalidRequest = () => 'Invalid OAuth authorization request. Missing or invalid parameters.';
	deniedError = () => 'Authorization request was denied.';
	approveFailed = (message: string) => `Could not approve authorization: ${message}`;
}

class Russian extends English {
	title = () => 'Авторизация доступа MCP';
	heading = () => 'Авторизация доступа MCP';
	signInPrompt = (host: string) => `Войдите, чтобы разрешить доступ MCP к ${host}.`;
	consentPrompt = (host: string) => `MCP-клиент запрашивает доступ только для чтения к ${host}.`;
	signedInAs = (name: string) => `Вы вошли как ${name}`;
	clientLabel = () => 'Клиент';
	redirectUriLabel = () => 'URI перенаправления';
	scopeLabel = () => 'Область доступа';
	permissionsNote = () =>
		'Это предоставит доступ только для чтения к деревьям, улицам и обращениям этого инстанса.';
	approveButton = () => 'Разрешить';
	approvingButton = () => 'Разрешение...';
	denyButton = () => 'Отклонить';
	invalidRequest = () =>
		'Некорректный запрос авторизации OAuth. Отсутствуют или неверны параметры.';
	deniedError = () => 'Запрос на авторизацию отклонён.';
	approveFailed = (message: string) => `Не удалось подтвердить авторизацию: ${message}`;
}

class Armenian extends English {
	title = () => 'Թույլատրել MCP մուտքը';
	heading = () => 'Թույլատրել MCP մուտքը';
	signInPrompt = (host: string) => `Մուտք գործեք՝ ${host}-ի համար MCP մուտքը թույլատրելու համար։`;
	consentPrompt = (host: string) => `MCP հաճախորդը հարցում է միայն ընթերցման մուտք դեպի ${host}։`;
	signedInAs = (name: string) => `Մուտք եք գործել որպես ${name}`;
	clientLabel = () => 'Հաճախորդ';
	redirectUriLabel = () => 'Վերահղման URI';
	scopeLabel = () => 'Հասանելիության շրջանակ';
	permissionsNote = () =>
		'Սա տրամադրում է միայն ընթերցման մուտք այս օրինակի ծառերին, փողոցներին և ծանուցումներին։';
	approveButton = () => 'Թույլատրել';
	approvingButton = () => 'Թույլատրվում է...';
	denyButton = () => 'Մերժել';
	invalidRequest = () =>
		'OAuth թույլտվության անվավեր հարցում։ Պարամետրերը բացակայում են կամ սխալ են։';
	deniedError = () => 'Թույլտվության հարցումը մերժվել է։';
	approveFailed = (message: string) => `Չհաջողվեց հաստատել թույլտվությունը. ${message}`;
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
