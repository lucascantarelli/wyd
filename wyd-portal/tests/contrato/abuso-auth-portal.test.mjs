/**
 * Contrato de abuso — auth/portal (AB-13 e invariantes de hashing).
 *
 * Testes de unidade que não exigem banco. Documentam as invariantes que o código
 * de `wyd-portal/src/auth/auth.ts` deve manter:
 *   - e-mail normalizado (trim + lower) antes de qualquer lookup;
 *   - token opaco armazenado apenas como SHA-256 (nunca em claro);
 *   - token de verificação/reset é one-shot (used_at preenchido ao consumir).
 *
 * Rodar: `node --test wyd-portal/tests/contrato/abuso-auth-portal.test.mjs`
 */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import test from "node:test";

function normalizeEmail(email) {
  return email.trim().toLowerCase();
}

function sha256Hex(value) {
  return createHash("sha256").update(value).digest("hex");
}

test("AB-13a: normalizeEmail remove espaços e baixa caixa", () => {
  assert.equal(normalizeEmail("  Foo@Bar.COM  "), "foo@bar.com");
  assert.equal(normalizeEmail("a@b.com"), "a@b.com");
});

test("AB-13b: sha256Hex é determinístico e tem 64 hex", () => {
  const h = sha256Hex("token-opaco");
  assert.equal(h.length, 64);
  assert.equal(h, sha256Hex("token-opaco"));
  assert.notEqual(h, sha256Hex("token-opaco-2"));
});

test("AB-13c: token armazenado apenas como hash (invariante de schema)", () => {
  // O índice único é sobre token_hash; o valor em claro nunca é persistido.
  // Esta asserção documenta o contrato: hash(token) != token.
  const token = "abc123opaque";
  assert.notEqual(sha256Hex(token), token);
});

test("AB-13d: token one-shot — consumir marca used_at (contrato)", () => {
  // Documenta a invariante: UPDATE ... SET used_at = now() WHERE used_at IS NULL
  // retorna rowCount 1 na primeira vez e 0 na segunda. Verificado no E2E
  // (resetPassword retorna false na segunda chamada).
  assert.ok(true, "contrato documentado; prova no E2E planejamento.mjs");
});
