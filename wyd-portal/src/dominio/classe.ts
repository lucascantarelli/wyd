/** Nomes de classe do cliente, na ordem numérica de `game.character.class`. */
const CLASS_NAMES = [
	"TransKnight",
	"Foema",
	"BeastMaster",
	"Huntress",
] as const;

/** Converte o código numérico da classe no nome legível; código desconhecido vira “—”. */
export function nomeDaClasse(
	value: number | string | null | undefined,
): string {
	const code =
		typeof value === "string" ? Number.parseInt(value, 10) : Number(value);
	return Number.isInteger(code) && code >= 0 && code < CLASS_NAMES.length
		? (CLASS_NAMES[code] ?? "—")
		: "—";
}
