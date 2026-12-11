class MobileSidebarStore {
	visible = $state<boolean>(false);

	toggle = () => {
		this.visible = !this.visible;
	};

	set = (v: boolean) => {
		this.visible = v;
	};
}

export const mobileSidebarStore = new MobileSidebarStore();
