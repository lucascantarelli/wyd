"use client";

import Link from "next/link";
import { useState, type FormEvent } from "react";

import { Field, FormStatus, messageOf, postJson, SubmitButton } from "./form";

export function ResetForm({ initialToken = "" }: { initialToken?: string }) {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState(false);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const password = String(data.get("password") ?? "");
    const confirm = String(data.get("confirm") ?? "");
    if (password !== confirm) {
      setError("as duas senhas precisam ser iguais");
      return;
    }

    setPending(true);
    setError(null);
    try {
      const result = await postJson("/api/auth/reset", {
        token: String(data.get("token") ?? ""),
        password,
      });
      if (!result.ok) {
        setError(messageOf(result, "não foi possível alterar a senha"));
        return;
      }
      setDone(true);
    } catch {
      setError("serviço indisponível; tente novamente");
    } finally {
      setPending(false);
    }
  }

  if (done) {
    return (
      <div className="form">
        <p className="status status-ok">Senha alterada. Todas as sessões antigas foram revogadas.</p>
        <Link className="button" href="/login">
          Entrar com a nova senha
        </Link>
      </div>
    );
  }

  return (
    <form className="form" onSubmit={submit} noValidate>
      <Field
        label="Token de redefinição"
        name="token"
        defaultValue={initialToken}
        autoComplete="one-time-code"
        required
      />
      <Field
        label="Nova senha (mínimo 12 caracteres)"
        name="password"
        type="password"
        autoComplete="new-password"
        minLength={12}
        maxLength={128}
        required
      />
      <Field
        label="Repita a nova senha"
        name="confirm"
        type="password"
        autoComplete="new-password"
        minLength={12}
        maxLength={128}
        required
      />
      <FormStatus error={error} />
      <SubmitButton pending={pending}>Alterar senha</SubmitButton>
    </form>
  );
}
