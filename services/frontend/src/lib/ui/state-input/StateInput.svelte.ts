export class StateInputLogic {
	open = $state(false);

	toggle = () => {
		this.open = !this.open;
	};

	select = (id: string, onChange: (value: string) => void) => {
		this.open = false;
		onChange(id);
	};
}
