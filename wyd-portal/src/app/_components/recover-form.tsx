"use client";

import Link from "next/link";
import { useState, type FormEvent } from "react";

import { Field, FormStatus, messageOf, postJson, SubmitButton } from "./form";

export function RecoverForm() {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [resetHref, setResetHref] = useState<string | null>(null);
  const [sent, setSent] = useState(false);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setError(null);
    const data = new FormData(event.currentTarget);

    try {
      const result = await postJson("/api/auth/recover", {
        email: String(data.get("email") ?? ""),
      });
      if (!result.ok) {
        setError(messageOf(result, "não foi possível solicitar a recuperação"));
        return;
      }
      const token = typeof result.data.resetToken === "string" ? result.data.resetToken : null;
      setResetHref(token ? `/redefinir?token=${encodeURIComponent(token)}` : null);
      setSent(true);
    } catch {
      setError("serviço indisponível; tente novamente");
    } finally {
      setPending(false);
    }
  }

  if (sent) {
    return (
      <div className="form">
        <p className="status status-ok">
          Se o e-mail existir, as instruções de recuperação foram geradas.
        </p>
        {resetHref ? (
          <>
            <Link className="button" href={resetHref}>
              Abrir link de redefinição
            </Link>
            <p className="hint">
              O link aparece aqui apenas no ambiente local; o envio por e-mail é uma fatia
              posterior.
            </p>
          </>
        ) : null}
      </div>
    );
  }

  return (
    <form className="form" onSubmit={submit} noValidate>
      <Field label="E-mail da conta" name="email" type="email" autoComplete="email" required />
      <FormStatus error={error} />
      <SubmitButton pending={pending}>Gerar instruções</SubmitButton>
    </form>
  );
}
