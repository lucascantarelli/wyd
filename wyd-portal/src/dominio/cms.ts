/** Validação pura do CMS. */

export function idValido(id: string): boolean {
	return /^\d+$/.test(id);
}

export function canalLauncherValido(channel: string): boolean {
	return channel === "stable" || channel === "beta";
}

export function versaoSemverValida(version: string): boolean {
	return /^\d+\.\d+\.\d+(-[a-z0-9.]+)?$/.test(version);
}

export function manifestoHttpsValido(url: string): boolean {
	return /^https:\/\//.test(url);
}

export function hashSha256Valido(hash: string): boolean {
	return /^[0-9a-f]{64}$/.test(hash);
}
