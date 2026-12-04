import { NextResponse } from "next/server";

import { body, fail, int, sameOrigin, sessionOr401, str } from "@/bff/api";
import { accountForPerson } from "@/bff/dominio/conta";
import { createListing, listMarket } from "@/bff/dominio/mercado";

export async function GET(request: Request) {
  try {
    const url = new URL(request.url);
    return NextResponse.json({
      listings: await listMarket({
        kind: url.searchParams.get("kind") ?? undefined,
        q: url.searchParams.get("q") ?? undefined,
        sort: url.searchParams.get("sort") ?? undefined,
      }),
    });
  } catch (error) {
    return fail(error);
  }
}

export async function POST(request: Request) {
  if (!sameOrigin(request)) return NextResponse.json({ error: "origem inválida" }, { status: 403 });
  const session = await sessionOr401();
  if (session instanceof NextResponse) return session;
  try {
    const data = await body(request);
    const accountId = await accountForPerson(session.personId, str(data.accountId) || undefined);
    const listing = await createListing({
      accountId,
      characterId: str(data.characterId),
      slot: int(data.slot),
      itemIndex: int(data.itemIndex),
      qty: int(data.qty, 1),
      price: int(data.price),
      kind: str(data.kind) === "leilao" ? "leilao" : "venda",
      endsAt: str(data.endsAt) || null,
      buyoutPrice: data.buyoutPrice ? int(data.buyoutPrice) : null,
      idempotencyKey: request.headers.get("idempotency-key"),
    });
    return NextResponse.json(listing, { status: listing.reused ? 200 : 201 });
  } catch (error) {
    return fail(error);
  }
}
