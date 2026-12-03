"use client";

import { useId, type InputHTMLAttributes, type ReactNode } from "react";

export interface FieldProps {
  label: string;
  name: string;
  type?: InputHTMLAttributes<HTMLInputElement>["type"];
  autoComplete?: string;
  required?: boolean;
  minLength?: number;
  maxLength?: number;
  defaultValue?: string;
  placeholder?: string;
}

export function Field({
  label,
  name,
  type = "text",
  autoComplete,
  required,
  minLength,
  maxLength,
  defaultValue,
  placeholder,
}: FieldProps) {
  const id = useId();
  return (
    <label className="field" htmlFor={id}>
      <span>{label}</span>
      <input
        id={id}
        name={name}
        type={type}
        autoComplete={autoComplete}
        required={required}
        minLength={minLength}
        maxLength={maxLength}
        defaultValue={defaultValue}
        placeholder={placeholder}
      />
    </label>
  );
}

export function CheckField({ label, name }: { label: ReactNode; name: string }) {
  const id = useId();
  return (
    <label className="check" htmlFor={id}>
      <input id={id} name={name} type="checkbox" required />
      <span>{label}</span>
    </label>
  );
}

export function FormStatus({ error, message }: { error?: string | null; message?: string | null }) {
  if (!error && !message) return null;
  return (
    <p className={error ? "status status-error" : "status status-ok"} role="status">
      {error ?? message}
    </p>
  );
}

export function SubmitButton({ pending, children }: { pending: boolean; children: ReactNode }) {
  return (
    <button className="button" type="submit" disabled={pending}>
      {pending ? "Enviando…" : children}
    </button>
  );
}

export interface ApiResult {
  ok: boolean;
  status: number;
  data: {
    error?: string;
    message?: string;
    code?: string;
    fields?: { path: string; message: string }[];
    [key: string]: unknown;
  };
}

export async function postJson(url: string, body: Record<string, unknown>): Promise<ApiResult> {
  const response = await fetch(url, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(body),
  });

  let data: ApiResult["data"] = {};
  try {
    data = (await response.json()) as ApiResult["data"];
  } catch {
    data = {};
  }
  return { ok: response.ok, status: response.status, data };
}

export function messageOf(result: ApiResult, fallback: string): string {
  return result.data.fields?.[0]?.message ?? result.data.error ?? result.data.message ?? fallback;
}

/** Só aceita caminho interno: evita transformar `?next=` em redirecionamento aberto. */
export function safeNext(value: string | null | undefined): string {
  return value && value.startsWith("/") && !value.startsWith("//") ? value : "/conta";
}
