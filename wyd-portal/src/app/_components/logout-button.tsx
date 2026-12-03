"use client";

import { useState } from "react";

export function LogoutButton() {
  const [pending, setPending] = useState(false);

  async function logout() {
    setPending(true);
    try {
      await fetch("/api/auth/logout", { method: "POST" });
    } finally {
      window.location.assign("/");
    }
  }

  return (
    <button className="button button-ghost" type="button" onClick={logout} disabled={pending}>
      {pending ? "Saindo…" : "Sair da conta"}
    </button>
  );
}
