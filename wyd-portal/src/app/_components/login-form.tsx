"use client";

import { useState, type FormEvent } from "react";

import { Field, FormStatus, messageOf, postJson, safeNext, SubmitButton } from "./form";

export function LoginForm({ next }: { next?: string }) {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setError(null);
    const data = new FormData(event.currentTarget);

    try {
      const result = await postJson("/api/auth/login", {
        email: String(data.get("email") ?? ""),
        password: String(data.get("password") ?? ""),
      });
      if (!result.ok) {
        setError(messageOf(result, "não foi possível entrar"));
        return;
      }
      window.location.assign(safeNext(next));
    } catch {
      setError("serviço indisponível; tente novamente");
    } finally {
      setPending(false);
    }
  }

  return (
    <form className="form" onSubmit={submit} noValidate>
      <Field label="E-mail" name="email" type="email" autoComplete="email" required />
      <Field label="Senha" name="password" type="password" autoComplete="current-password" required />
      <FormStatus error={error} />
      <SubmitButton pending={pending}>Entrar</SubmitButton>
    </form>
  );
}
