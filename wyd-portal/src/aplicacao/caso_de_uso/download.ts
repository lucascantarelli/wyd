import type { Leitura } from "@/aplicacao/porta/leitura";

export async function ultimaVersao(leitura: Leitura) {
	const launcher = await leitura.getLauncher();
	if (!launcher) return null;
	return { ...launcher, released_at: new Date(launcher.released_at) };
}
