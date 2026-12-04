import Link from "next/link";
import { notFound } from "next/navigation";

import { characterProfile } from "@/bff/dominio/armaria";

export const dynamic = "force-dynamic";

const SLOT_NAME = ["Capacete", "Armadura", "Calça", "Luva", "Bota", "Arma", "Escudo", "Capa",
  "Anel", "Colar", "Brinco", "Cinto", "Orbe", "Asa", "Montaria", "Item especial"];

export default async function CharacterPage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ ordem?: string }>;
}) {
  const { id } = await params;
  const { ordem } = await searchParams;
  const profile = await characterProfile(id);
  if (!profile) notFound();
  const { character, equipment } = profile;
  if (ordem === "nome") equipment.sort((a, b) => (a.name ?? "").localeCompare(b.name ?? ""));
  else if (ordem === "refino") equipment.sort((a, b) => b.refine - a.refine);
  else equipment.sort((a, b) => a.slot - b.slot);
  const bySlot = new Map(equipment.map((item) => [item.slot, item]));

  return (
    <main className="page">
      <p className="eyebrow">Perfil público · sem sessão</p>
      <h1>{character.name}</h1>
      <p className="lead">
        Classe {character.class} · nível {character.level} · tier {character.tier}
        {character.guild_name ? ` · guilda ${character.guild_name} (${character.guild_role})` : " · sem guilda"}
      </p>
      <p className="hint">Content version {character.content_version}. Nenhum dado de conta, e-mail, IP, sessão ou ouro é exposto.</p>

      <section className="card">
        <div className="account-head">
          <h2>Equipamento</h2>
          <div>
            <Link className="button button-ghost" href="?ordem=slot">Slot</Link>{" "}
            <Link className="button button-ghost" href="?ordem=nome">Nome</Link>{" "}
            <Link className="button button-ghost" href="?ordem=refino">Refino</Link>
          </div>
        </div>
        <div className="table-wrap">
          <table className="table">
            <thead><tr><th>Slot</th><th>Item</th><th>Refino</th><th>Efeitos</th></tr></thead>
            <tbody>
              {SLOT_NAME.map((name, slot) => {
                const item = bySlot.get(slot);
                if (!item) return <tr className="slot-empty" key={slot}><td>{slot}</td><td>{name} — vazio</td><td>—</td><td>—</td></tr>;
                return (
                  <tr key={slot}>
                    <td>{slot}</td>
                    <td>
                      {item.name ? <Link href={`/wydpedia/item/${item.item_index}`}>{item.name}</Link> : <span>Item #{item.item_index} não catalogado</span>}
                      {item.ancient ? <span className="chip">ancient</span> : null}
                    </td>
                    <td>+{item.refine}</td>
                    <td>{item.effect_names?.length ? item.effect_names.join(", ") : "—"}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </section>

      <section className="card">
        <h2>Habilidades</h2>
        {profile.skills.length === 0 ? <p>Nenhuma habilidade aprendida.</p> : (
          <ul>
            {profile.skills.map((skill) => (
              <li key={`${skill.category}-${skill.skill_index}`}>
                {skill.name ?? `Skill #${skill.skill_index}`} <span className="chip">categoria {skill.category}</span>{" "}
                <span className="hint">maestria {skill.mastery}</span>
              </li>
            ))}
          </ul>
        )}
        <p className="notice">
          A ficha publica o efeito provado e declara a origem (<code>effect_names</code>). Dano, alcance e
          durabilidade não viram número enquanto não houver captura.
        </p>
      </section>
    </main>
  );
}
