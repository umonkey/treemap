<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
</script>

<svelte:head>
	<title>{appLocale.sidePrivacy()} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="privacy-title">{appLocale.sidePrivacy()}</h2>
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={680}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<div class="privacy-body">
		<article>
			<p>
				This Privacy Policy describes how we collect, use, and handle your personal information when
				you use the Tree Map application.
			</p>

			<h3>Information We Collect</h3>
			<ul>
				<li>
					<strong>Account Information:</strong> when you sign in using Google, we receive your email address,
					name, and profile picture. This information is used to identify your contributions to the tree
					map.
				</li>
				<li>
					<strong>Location Data:</strong> the application uses your device's location to show your position
					on the map and to allow you to accurately add trees to the database. We do not track your location
					in the background.
				</li>
				<li>
					<strong>Photos:</strong> if you choose to upload photos of trees, these photos are stored on
					our servers and made public as part of the tree map.
				</li>
				<li>
					<strong>Device Info:</strong> we may collect basic information about your device and application
					performance to help us fix bugs and improve the app.
				</li>
			</ul>

			<h3>How We Use Information</h3>
			<p>We use the collected information to:</p>
			<ul>
				<li>Provide and maintain the tree mapping service.</li>
				<li>Attribute tree data and photos to their respective contributors.</li>
				<li>Communicate with you regarding your contributions if necessary.</li>
				<li>Analyze and improve the application performance.</li>
			</ul>

			<h3>Data Storage and Security</h3>
			<p>
				Your data is stored securely on our servers. We implement appropriate technical and
				organizational measures to protect your personal information.
			</p>

			<h3>Your Rights</h3>
			<p>You have the right to:</p>
			<ul>
				<li>Access the personal information we hold about you.</li>
				<li>Request the deletion of your account and associated personal data.</li>
				<li>Object to the processing of your data.</li>
			</ul>

			<h3>Contact Us</h3>
			<p>
				If you have any questions about this Privacy Policy or our data practices, please contact us
				via GitHub issues or at the contact email provided in the Google Play Store.
			</p>
		</article>
	</div>
</MapPanel>

<style>
	.privacy-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.privacy-body {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
	}

	article {
		line-height: 1.6;
		color: var(--text-secondary);
		font-size: var(--text-sm);
	}

	p {
		margin: 0 0 12px;
	}

	h3 {
		margin: 18px 0 8px;
		color: var(--text-primary);
		font-size: var(--text-sm);
		font-weight: 700;
	}

	h3:first-child {
		margin-top: 0;
	}

	ul {
		margin: 0 0 12px;
		padding-left: 20px;
	}

	li {
		margin: 0 0 6px;
	}

	strong {
		color: var(--text-primary);
		font-weight: 600;
	}

	@media screen and (max-width: 767px) {
		.privacy-body {
			padding: 14px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
