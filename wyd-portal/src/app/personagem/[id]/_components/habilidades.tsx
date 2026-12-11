import type { Skill } from "@/bff/dominio/armaria";

/** Habilidades aprendidas e o aviso do que a ficha não publica. */
export function HabilidadesCartao({ skills }: { skills: Skill[] }) {
	return (
		<section className="card">
			<h2>Habilidades</h2>
			{skills.length === 0 ? (
				<p>Nenhuma habilidade aprendida.</p>
			) : (
				<ul>
					{skills.map((skill) => (
						<li key={`${skill.category}-${skill.skill_index}`}>
							{skill.name ?? `Skill #${skill.skill_index}`}{" "}
							<span className="chip">
								{skill.lineage_name ?? "sem linhagem no catálogo"}
							</span>{" "}
							<span className="hint">
								maestria {skill.mastery} · categoria {skill.category}
							</span>
						</li>
					))}
				</ul>
			)}
			<p className="notice">
				A ficha publica o efeito provado e declara a origem (
				<code>effect_names</code>). Dano, alcance e durabilidade não viram
				número enquanto não houver captura.
			</p>
			<p className="hint">
				O chip da habilidade é o nome da linhagem em{" "}
				<code>content.skill_lineage</code>. A categoria ao lado é o bloco de
				índice do cliente (<code>skill_index / 64</code>), não a classe nem a
				linhagem: skill que o catálogo não classificou aparece como “sem
				linhagem no catálogo” em vez de receber nome por dedução.
			</p>
		</section>
	);
}
