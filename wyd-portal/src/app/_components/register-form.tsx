"use client";

import Link from "next/link";
import { useState, type FormEvent } from "react";

import { CheckField, Field, FormStatus, messageOf, postJson, SubmitButton } from "./form";

export function RegisterForm() {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [verifyHref, setVerifyHref] = useState<string | null>(null);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setError(null);
    const data = new FormData(event.currentTarget);

    try {
      const result = await postJson("/api/auth/register", {
        email: String(data.get("email") ?? ""),
        password: String(data.get("password") ?? ""),
        displayName: String(data.get("displayName") ?? ""),
        acceptTerms: data.get("acceptTerms") === "on",
        acceptPrivacy: data.get("acceptPrivacy") === "on",
      });
      if (!result.ok) {
        setError(messageOf(result, "não foi possível criar a conta"));
        return;
      }
      const token = typeof result.data.verificationToken === "string" ? result.data.verificationToken : null;
      if (token) {
        setVerifyHref(`/verificar?token=${encodeURIComponent(token)}`);
      } else {
        setVerifyHref("/verificar");
      }
    } catch {
      setError("serviço indisponível; tente novamente");
    } finally {
      setPending(false);
    }
  }

  if (verifyHref) {
    return (
      <div className="form">
        <p className="status status-ok">Conta criada. Falta confirmar o e-mail para ativá-la.</p>
        <Link className="button" href={verifyHref}>
          Confirmar e-mail
        </Link>
        <p className="hint">
          O envio por e-mail é uma fatia posterior. Neste ambiente local o link aparece aqui para
          fechar o fluxo; fora dele, o token não sai do servidor.
        </p>
      </div>
    );
  }

  return (
    <form className="form" onSubmit={submit} noValidate>
      <Field
        label="Nome de exibição"
        name="displayName"
        autoComplete="nickname"
        minLength={2}
        maxLength={32}
        required
      />
      <Field label="E-mail" name="email" type="email" autoComplete="email" required />
      <Field
        label="Senha (mínimo 12 caracteres)"
        name="password"
        type="password"
        autoComplete="new-password"
        minLength={12}
        maxLength={128}
        required
      />
      <CheckField name="acceptTerms" label="Li e aceito os termos de uso." />
      <CheckField name="acceptPrivacy" label="Li e aceito a política de privacidade." />
      <FormStatus error={error} />
      <SubmitButton pending={pending}>Criar conta</SubmitButton>
    </form>
  );
}
