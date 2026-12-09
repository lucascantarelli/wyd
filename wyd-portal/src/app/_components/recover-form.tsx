"use client";

import Link from "next/link";
import { useState, type FormEvent } from "react";

import { Field, FormStatus, messageOf, postJson, SubmitButton } from "./form";

/** Pedido de recuperação: ou o link local de redefinição, ou o erro a mostrar. */
type RecoverOutcome = { resetHref: string | null } | { error: string };

/** Pede as instruções ao BFF e devolve o link local de redefinição ou o erro. */
async function requestRecovery(data: FormData): Promise<RecoverOutcome> {
  try {
    const result = await postJson("/api/auth/recover", {
      email: String(data.get("email") ?? ""),
    });
    if (!result.ok) {
      return { error: messageOf(result, "não foi possível solicitar a recuperação") };
    }
    const token = typeof result.data.resetToken === "string" ? result.data.resetToken : null;
    return { resetHref: token ? `/redefinir?token=${encodeURIComponent(token)}` : null };
  } catch {
    return { error: "serviço indisponível; tente novamente" };
  }
}

export function RecoverForm() {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [resetHref, setResetHref] = useState<string | null>(null);
  const [sent, setSent] = useState(false);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setError(null);
    const outcome = await requestRecovery(new FormData(event.currentTarget));
    if ("error" in outcome) {
      setError(outcome.error);
      setPending(false);
      return;
    }
    setResetHref(outcome.resetHref);
    setSent(true);
    setPending(false);
  }

  if (sent) {
    return <RecoverySentNotice resetHref={resetHref} />;
  }

  return (
    <form className="form" onSubmit={submit} noValidate>
      <Field label="E-mail da conta" name="email" type="email" autoComplete="email" required />
      <FormStatus error={error} />
      <SubmitButton pending={pending}>Gerar instruções</SubmitButton>
    </form>
  );
}

/** Fim do fluxo: instruções geradas e, no ambiente local, o link de redefinição. */
function RecoverySentNotice({ resetHref }: { resetHref: string | null }) {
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
