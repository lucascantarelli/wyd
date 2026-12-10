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

/** Grupos de slot de `?categoria=` (`RF-POR-022`). `asa`, `montaria` e `item especial` (13–15) não
 *  entram em nenhum dos três: aparecem na tabela sem filtro e em nenhuma categoria. */
const SLOT_GROUPS: Record<string, { label: string; slots: number[] }> = {
  armadura: { label: "Armadura", slots: [0, 1, 2, 3, 4] },
  arma: { label: "Arma", slots: [5, 6] },
  acessorio: { label: "Acessório", slots: [7, 8, 9, 10, 11, 12, 13, 14] },
};

type Filtro = { grupo?: string; termo: string };

/** Sem caixa e sem acento, para `?texto=espada` achar "Espada" e `?texto=acessorio` achar "Acessório". */
function semAcento(texto: string): string {
  return texto.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
}

/** Categoria fora do mapa e texto vazio não filtram nada: o parâmetro errado não esconde item. */
function normalizeFilter(categoria?: string, texto?: string): Filtro {
  return {
    grupo: categoria && SLOT_GROUPS[categoria] ? categoria : undefined,
    termo: semAcento(texto?.trim() ?? ""),
  };
}

/** Aplica o filtro antes da ordenação. Item sem nome no catálogo não casa texto, e a combinação com
 *  `?ordem=` não descarta linha que casou. */
function filterEquipment(equipment: EquipmentItem[], filtro: Filtro): EquipmentItem[] {
  const slots = filtro.grupo ? new Set(SLOT_GROUPS[filtro.grupo].slots) : null;
  return equipment.filter((item) => {
    if (slots && !slots.has(item.slot)) return false;
    if (filtro.termo && !semAcento(item.name ?? "").includes(filtro.termo)) return false;
    return true;
  });
}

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

/** Linhas da tabela na ordem pedida. Sem filtro, os 16 slots aparecem em ordem de slot; por nome ou
 *  refino, os slots preenchidos vêm na ordem pedida e os vazios fecham a lista em ordem de slot.
 *  Com filtro, só as linhas que casam aparecem, e o resumo acima da tabela diz quantos slots sobraram. */
function equipmentRows(equipment: EquipmentItem[], ordem: string | undefined, filtrando: boolean): SlotRowData[] {
  const ordenados = sortEquipment(equipment, ordem);
  if (filtrando) return ordenados.map((item) => ({ slot: item.slot, item }));
  if (ordem !== "nome" && ordem !== "refino") {
    const bySlot = new Map(equipment.map((item) => [item.slot, item]));
    return SLOT_NAME.map((_, slot) => ({ slot, item: bySlot.get(slot) }));
  }
  const preenchidos: SlotRowData[] = ordenados.map((item) => ({ slot: item.slot, item }));
  const ocupados = new Set(equipment.map((item) => item.slot));
  const vazios: SlotRowData[] = SLOT_NAME.map((_, slot) => slot)
    .filter((slot) => !ocupados.has(slot))
    .map((slot) => ({ slot }));
  return [...preenchidos, ...vazios];
}

/** URL da própria página só com os parâmetros que continuam valendo. */
function hrefDoPerfil({ ordem, categoria, texto }: { ordem?: string; categoria?: string; texto?: string }): string {
  const params = new URLSearchParams();
  if (ordem) params.set("ordem", ordem);
  if (categoria) params.set("categoria", categoria);
  if (texto) params.set("texto", texto);
  const query = params.toString();
  return query ? `?${query}` : "?";
}

export default async function CharacterPage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ ordem?: string; categoria?: string; texto?: string }>;
}) {
  const { id } = await params;
  const { ordem, categoria, texto } = await searchParams;
  const profile = await characterProfile(id);
  if (!profile) notFound();
  const { character, equipment } = profile;
  const filtro = normalizeFilter(categoria, texto);

  return (
    <main className="page">
      <CharacterHeading character={character} />
      <EquipmentCard
        characterId={character.character_id}
        equipment={equipment}
        ordem={ordem}
        filtro={filtro}
        texto={texto?.trim()}
      />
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

/** Tabela dos dezesseis slots, com os links de ordenação e o filtro por categoria e texto. */
function EquipmentCard({
  characterId,
  equipment,
  ordem,
  filtro,
  texto,
}: {
  characterId: string;
  equipment: EquipmentItem[];
  ordem?: string;
  filtro: Filtro;
  texto?: string;
}) {
  const filtrando = Boolean(filtro.grupo || filtro.termo);
  const linhas = equipmentRows(filterEquipment(equipment, filtro), ordem, filtrando);
  return (
    <section className="card">
      <div className="account-head">
        <h2>Equipamento</h2>
        <div>
          <Link className="button button-ghost" href={hrefDoPerfil({ ordem: "slot", categoria: filtro.grupo, texto })}>Slot</Link>{" "}
          <Link className="button button-ghost" href={hrefDoPerfil({ ordem: "nome", categoria: filtro.grupo, texto })}>Nome</Link>{" "}
          <Link className="button button-ghost" href={hrefDoPerfil({ ordem: "refino", categoria: filtro.grupo, texto })}>Refino</Link>
        </div>
      </div>
      <form className="form compact" action={`/personagem/${characterId}`} method="get">
        {ordem ? <input type="hidden" name="ordem" value={ordem} /> : null}
        <label className="field">
          <span>Categoria</span>
          <select name="categoria" defaultValue={filtro.grupo ?? ""}>
            <option value="">Todas</option>
            {Object.entries(SLOT_GROUPS).map(([slug, grupo]) => (
              <option key={slug} value={slug}>{grupo.label}</option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Texto no nome</span>
          <input name="texto" defaultValue={texto ?? ""} maxLength={40} placeholder="ex.: espada" />
        </label>
        <button className="button" type="submit">Filtrar</button>
        {filtrando ? <Link className="button button-ghost" href={hrefDoPerfil({ ordem })}>Limpar</Link> : null}
      </form>
      {filtrando ? <p className="hint">{`${linhas.length} de ${SLOT_NAME.length} slots com o filtro.`}</p> : null}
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
      {filtrando && linhas.length === 0 ? (
        <p>Nenhum item corresponde ao filtro. <Link href={hrefDoPerfil({ ordem })}>Limpar filtro</Link>.</p>
      ) : null}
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
