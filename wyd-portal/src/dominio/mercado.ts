/** Formatação pura do mercado. */

export function money(value: string | number): string {
	return new Intl.NumberFormat("pt-BR").format(Number(value));
}

export function dataHora(value: string | Date | null | undefined): string {
	return value ? new Date(value).toLocaleString("pt-BR") : "—";
}
