"use client";

import { useState, type FormEvent } from "react";

export interface ApiField {
  name: string;
  label: string;
  type?: string;
  required?: boolean;
  placeholder?: string;
  defaultValue?: string;
  options?: { value: string; label: string }[];
}

/** Monta o corpo: `extra` primeiro, cada campo da forma por cima, número quando `type` pede. */
function montarPayload(
  fields: ApiField[],
  data: FormData,
  extra?: Record<string, string | number | boolean>,
): Record<string, unknown> {
  const payload: Record<string, unknown> = { ...extra };
  for (const field of fields) {
    const value = data.get(field.name);
    payload[field.name] = field.type === "number" ? Number(value) : String(value ?? "");
  }
  return payload;
}

/** Envia o corpo e devolve a mensagem de erro, ou `null` quando a operação concluiu. */
async function enviarFormulario(
  endpoint: string,
  payload: Record<string, unknown>,
  mfa: FormDataEntryValue | null,
): Promise<string | null> {
  try {
    const response = await fetch(endpoint, {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "idempotency-key": crypto.randomUUID(),
        ...(mfa ? { "x-mfa-code": String(mfa) } : {}),
      },
      body: JSON.stringify(payload),
    });
    const result = (await response.json().catch(() => ({}))) as { error?: string };
    if (!response.ok) {
      return result.error ?? "operação recusada";
    }
    return null;
  } catch {
    return "serviço indisponível";
  }
}

/** Um campo do formulário: `select` quando há opções, `input` em todos os outros casos. */
function CampoFormulario({ field }: { field: ApiField }) {
  if (field.options) {
    return (
      <label className="field">
        <span>{field.label}</span>
        <select name={field.name} defaultValue={field.defaultValue} required={field.required}>
          {field.options.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      </label>
    );
  }
  return (
    <label className="field">
      <span>{field.label}</span>
      <input
        name={field.name}
        type={field.type ?? "text"}
        required={field.required}
        placeholder={field.placeholder}
        defaultValue={field.defaultValue}
      />
    </label>
  );
}

export function ApiForm({
  endpoint,
  fields,
  submit,
  extra,
  success = "Operação concluída.",
}: {
  endpoint: string;
  fields: ApiField[];
  submit: string;
  extra?: Record<string, string | number | boolean>;
  success?: string;
}) {
  const [pending, setPending] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setMessage(null);
    setError(null);
    const data = new FormData(event.currentTarget);
    const recusa = await enviarFormulario(
      endpoint,
      montarPayload(fields, data, extra),
      data.get("mfa"),
    );
    if (recusa) {
      setError(recusa);
      setPending(false);
      return;
    }
    setMessage(success);
    setTimeout(() => window.location.reload(), 400);
    setPending(false);
  }

  return (
    <form className="form compact" onSubmit={onSubmit}>
      {fields.map((field) => (
        <CampoFormulario key={field.name} field={field} />
      ))}
      {error ? <p className="status status-error">{error}</p> : null}
      {message ? <p className="status status-ok">{message}</p> : null}
      <button className="button" type="submit" disabled={pending}>
        {pending ? "Enviando…" : submit}
      </button>
    </form>
  );
}

export function ActionButton({
  endpoint,
  payload,
  label,
  headers,
}: {
  endpoint: string;
  payload: Record<string, unknown>;
  label: string;
  headers?: Record<string, string>;
}) {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function run() {
    setPending(true);
    setError(null);
    try {
      const response = await fetch(endpoint, {
        method: "POST",
        headers: { "content-type": "application/json", ...headers },
        body: JSON.stringify(payload),
      });
      if (!response.ok) {
        const data = (await response.json().catch(() => ({}))) as { error?: string };
        setError(data.error ?? "operação recusada");
        return;
      }
      window.location.reload();
    } catch {
      setError("serviço indisponível");
    } finally {
      setPending(false);
    }
  }

  return (
    <span>
      <button className="button button-ghost" type="button" onClick={run} disabled={pending}>
        {pending ? "…" : label}
      </button>
      {error ? <small className="status status-error">{error}</small> : null}
    </span>
  );
}
