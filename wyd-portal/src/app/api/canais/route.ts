import { NextResponse } from "next/server";

import { fail } from "@/adaptadores/entrada/http/api";
import { publicChannels } from "@/aplicacao/caso_de_uso/canais";

export const dynamic = "force-dynamic";

export async function GET() {
	try {
		return NextResponse.json(await publicChannels());
	} catch (error) {
		return fail(error);
	}
}
