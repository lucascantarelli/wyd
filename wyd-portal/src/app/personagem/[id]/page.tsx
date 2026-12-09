import Link from "next/link";
import { notFound } from "next/navigation";

import { characterProfile } from "@/bff/dominio/armaria";
import type { CharacterProfile } from "@/bff/dominio/armaria";

export const dynamic = "force-dynamic";

type Character = CharacterProfile["character"];
type EquipmentItem = CharacterProfile["equipment"][number];
type Skill = CharacterProfile["skills"][number];

const SLOT_NAME = ["Capacete", "Armadura", "Calça", "Luva", "Bota", "Arma", "Escudo", "Capa",
  "Anel", "Colar", "Brinco", "Cinto", "Orbe", "Asa", "Montaria", "Item especial"];

/** Ordena o equipamento pelo critério de `?ordem=`; sem critério, por slot. O desempate é o
 *  slot, como pede `RF-POR-022`, para a ordem ser estável. */
function sortEquipment(equipment: EquipmentItem[], ordem?: string): EquipmentItem[] {
  const lista = [...equipment];
  if (ordem === "nome") {
    lista.sort((a, b) => (a.name ?? "").localeCompare(b.name ?? "") || a.slot - b.slot);
  } else if (ordem === "refino") {
    lista.sort((a, b) => b.refine - a.refine || a.slot - b.slot);
  } else {
    lista.sort((a, b) => a.slot - b.slot);
  }
  return lista;
}

type SlotRowData = { slot: number; item?: EquipmentItem };

/** Linhas da tabela na ordem pedida. Sem critério, os 16 slots aparecem em ordem de slot;
 *  por nome ou refino, os slots preenchidos vêm na ordem pedida e os vazios fecham a lista em
 *  ordem de slot. Nenhum slot some e nenhum campo novo entra na tela. */
function equipmentRows(equipment: EquipmentItem[], ordem?: string): SlotRowData[] {
  if (ordem !== "nome" && ordem !== "refino") {
    const bySlot = new Map(equipment.map((item) => [item.slot, item]));
    return SLOT_NAME.map((_, slot) => ({ slot, item: bySlot.get(slot) }));
  }
  const preenchidos: SlotRowData[] = equipment.map((item) => ({ slot: item.slot, item }));
  const ocupados = new Set(equipment.map((item) => item.slot));
  const vazios: SlotRowData[] = SLOT_NAME.map((_, slot) => slot)
    .filter((slot) => !ocupados.has(slot))
    .map((slot) => ({ slot }));
  return [...preenchidos, ...vazios];
}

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

  return (
    <main className="page">
      <CharacterHeading character={character} />
      <EquipmentCard equipment={sortEquipment(equipment, ordem)} ordem={ordem} />
      <SkillsCard skills={profile.skills} />
    </main>
  );
}

/** Cabeçalho público: identidade do personagem e o que a view nunca expõe. */
function CharacterHeading({ character }: { character: Character }) {
  return (
    <>
      <p className="eyebrow">Perfil público · sem sessão</p>
      <h1>{character.name}</h1>
      <p className="lead">
        Classe {character.class} · nível {character.level} · tier {character.tier}
        {character.guild_name ? ` · guilda ${character.guild_name} (${character.guild_role})` : " · sem guilda"}
      </p>
      <p className="hint">Content version {character.content_version}. Nenhum dado de conta, e-mail, IP, sessão ou ouro é exposto.</p>
    </>
  );
}

/** Tabela dos dezesseis slots, com os links de ordenação. */
function EquipmentCard({ equipment, ordem }: { equipment: EquipmentItem[]; ordem?: string }) {
  const linhas = equipmentRows(equipment, ordem);
  return (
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
            {linhas.map(({ slot, item }) => (
              <SlotRow key={slot} slot={slot} name={SLOT_NAME[slot]} item={item} />
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}

/** Uma linha da tabela: slot vazio mostra o nome do slot e travessões. */
function SlotRow({ slot, name, item }: { slot: number; name: string; item?: EquipmentItem }) {
  if (!item) {
    return <tr className="slot-empty"><td>{slot}</td><td>{name} — vazio</td><td>—</td><td>—</td></tr>;
  }
  return (
    <tr>
      <td>{slot}</td>
      <td>
        {item.name ? <Link href={`/wydpedia/item/${item.item_index}`}>{item.name}</Link> : <span>Item #{item.item_index} não catalogado</span>}
        {item.ancient ? <span className="chip">ancient</span> : null}
      </td>
      <td>+{item.refine}</td>
      <td>{item.effect_names?.length ? item.effect_names.join(", ") : "—"}</td>
    </tr>
  );
}

/** Habilidades aprendidas e o aviso do que a ficha não publica. */
function SkillsCard({ skills }: { skills: Skill[] }) {
  return (
    <section className="card">
      <h2>Habilidades</h2>
      {skills.length === 0 ? <p>Nenhuma habilidade aprendida.</p> : (
        <ul>
          {skills.map((skill) => (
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
  );
}
