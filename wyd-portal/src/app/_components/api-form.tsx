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
    const payload: Record<string, unknown> = { ...extra };
    for (const field of fields) {
      const value = data.get(field.name);
      payload[field.name] = field.type === "number" ? Number(value) : String(value ?? "");
    }
    try {
      const response = await fetch(endpoint, {
        method: "POST",
        headers: {
          "content-type": "application/json",
          "idempotency-key": crypto.randomUUID(),
          ...(data.get("mfa") ? { "x-mfa-code": String(data.get("mfa")) } : {}),
        },
        body: JSON.stringify(payload),
      });
      const result = (await response.json().catch(() => ({}))) as { error?: string };
      if (!response.ok) {
        setError(result.error ?? "operação recusada");
        return;
      }
      setMessage(success);
      setTimeout(() => window.location.reload(), 400);
    } catch {
      setError("serviço indisponível");
    } finally {
      setPending(false);
    }
  }

  return (
    <form className="form compact" onSubmit={onSubmit}>
      {fields.map((field) =>
        field.options ? (
          <label className="field" key={field.name}>
            <span>{field.label}</span>
            <select name={field.name} defaultValue={field.defaultValue} required={field.required}>
              {field.options.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
        ) : (
          <label className="field" key={field.name}>
            <span>{field.label}</span>
            <input
              name={field.name}
              type={field.type ?? "text"}
              required={field.required}
              placeholder={field.placeholder}
              defaultValue={field.defaultValue}
            />
          </label>
        ),
      )}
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
