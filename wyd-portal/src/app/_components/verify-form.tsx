"use client";

import Link from "next/link";
import { useState, type FormEvent } from "react";

import { Field, FormStatus, messageOf, postJson, SubmitButton } from "./form";

export function VerifyForm({ initialToken = "" }: { initialToken?: string }) {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState(false);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setError(null);
    const data = new FormData(event.currentTarget);

    try {
      const result = await postJson("/api/auth/verify", {
        token: String(data.get("token") ?? ""),
      });
      if (!result.ok) {
        setError(messageOf(result, "token inválido"));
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
        <p className="status status-ok">E-mail confirmado. Sua conta está ativa.</p>
        <Link className="button" href="/login">
          Entrar
        </Link>
      </div>
    );
  }

  return (
    <form className="form" onSubmit={submit} noValidate>
      <Field
        label="Token de confirmação"
        name="token"
        defaultValue={initialToken}
        autoComplete="one-time-code"
        required
      />
      <FormStatus error={error} />
      <SubmitButton pending={pending}>Confirmar e-mail</SubmitButton>
    </form>
  );
}
