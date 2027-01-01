// Guarda de integridade do `.github/`: referência local ausente, action sem pin por
// SHA, imagem sem digest, check obrigatório ausente ou filtro `paths:` no pipeline de
// PR reprovam antes do run.

import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

const RAIZ = resolve(import.meta.dirname, "../../..");
const WORKFLOWS = join(RAIZ, ".github", "workflows");
const ACTIONS = join(RAIZ, ".github", "actions");

function lerYaml() {
  const workflows = readdirSync(WORKFLOWS)
    .filter((nome) => nome.endsWith(".yml"))
    .map((nome) => join(WORKFLOWS, nome));
  const actions = readdirSync(ACTIONS, { withFileTypes: true })
    .filter((item) => item.isDirectory())
    .map((item) => join(ACTIONS, item.name, "action.yml"))
    .filter((caminho) => existsSync(caminho));
  return [...workflows, ...actions].map((arquivo) => ({
    arquivo,
    texto: readFileSync(arquivo, "utf8"),
    nome: arquivo.replace(RAIZ, ""),
  }));
}

test("toda referência local do `.github/` existe na árvore", () => {
  const faltando = [];
  for (const { nome, texto } of lerYaml()) {
    for (const achado of texto.matchAll(/uses:\s+\.\/([^\s#]+)/g)) {
      const alvo = achado[1];
      const caminho = alvo.endsWith(".yml") ? join(RAIZ, alvo) : join(RAIZ, alvo, "action.yml");
      if (!existsSync(caminho)) faltando.push(`${nome}: ${alvo}`);
    }
    for (const achado of texto.matchAll(/\b(?:bash|node)\s+["']?([A-Za-z0-9_./-]+\.(?:sh|mjs))["']?/g)) {
      const alvo = achado[1];
      if (!alvo.startsWith("/") && !existsSync(join(RAIZ, alvo))) faltando.push(`${nome}: ${alvo}`);
    }
  }
  assert.deepEqual(faltando, [], `referência local ausente:\n${faltando.join("\n")}`);
});

test("actions de terceiro têm SHA de 40 hex e services têm digest", () => {
  const soltas = [];
  for (const { nome, texto } of lerYaml()) {
    for (const linha of texto.split(/\r?\n/)) {
      const limpa = linha.replace(/\s+#.*$/, "").trim();
      const action = /^uses:\s+(.+)$/.exec(limpa);
      if (action && !action[1].startsWith("./") && !action[1].startsWith("docker://")) {
        if (!/@[0-9a-f]{40}$/.test(action[1])) soltas.push(`${nome}: ${action[1]}`);
      }
      const imagem = /^\s*image:\s*(\S+)\s*$/.exec(limpa);
      if (imagem && !/@sha256:[0-9a-f]{64}$/.test(imagem[1])) soltas.push(`${nome}: ${imagem[1]}`);
    }
  }
  assert.deepEqual(soltas, [], `referência sem pin:\n${soltas.join("\n")}`);
});

test("ci.yml mantém os quatro checks obrigatórios e não filtra por paths", () => {
  const ci = readFileSync(join(WORKFLOWS, "ci.yml"), "utf8");
  assert.match(ci, /^  gate-code:$/m);
  assert.match(ci, /^  gate-db:$/m);
  assert.match(ci, /^  verificar:$/m);
  assert.match(ci, /^\s{4}name: gate-docs$/m);
  assert.match(ci, /^  gate-security:$/m);
  assert.doesNotMatch(ci, /^\s+paths:/m, "check obrigatório não pode ser filtrado por paths");
});

test("todo workflow declara permissions no topo e nenhum usa write-all", () => {
  for (const { nome, texto } of lerYaml().filter(({ nome }) => nome.startsWith("/.github/workflows/"))) {
    assert.match(texto, /^permissions:/m, `${nome} sem permissions no topo`);
    assert.doesNotMatch(texto, /write-all/, `${nome} usa write-all`);
  }
});
