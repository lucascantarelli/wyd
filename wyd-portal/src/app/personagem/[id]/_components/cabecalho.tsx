import type { Character } from "@/dominio/armaria";
import { nomeDaClasse } from "@/dominio/classe";

/** `RNF-POR-008`: a tela declara o instante da leitura. O instante é do servidor, em UTC, para a
 *  hora não depender da máquina de quem abre a página. */
export function instanteUTC(data: Date): string {
	const iso = data.toISOString();
	return `${iso.slice(0, 10)} ${iso.slice(11, 19)} UTC`;
}

/** Cabeçalho público: identidade do personagem, o instante da leitura e o que a view nunca expõe. */
export function PerfilCabecalho({ character }: { character: Character }) {
	return (
		<>
			<p className="eyebrow">Perfil público · sem sessão</p>
			<h1>{character.name}</h1>
			<p className="lead">
				Classe {nomeDaClasse(character.class)} · nível {character.level} · tier{" "}
				{character.tier}
				{character.guild_name
					? ` · guilda ${character.guild_name} (${character.guild_role})`
					: " · sem guilda"}
			</p>
			<p className="hint">
				Content version {character.content_version}. Leitura do banco em{" "}
				{instanteUTC(new Date())}: a página é montada a cada pedido, então a
				janela de cache é de 0 s. Nenhum dado de conta, e-mail, IP, sessão ou
				ouro é exposto.
			</p>
		</>
	);
}
