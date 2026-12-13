import { z } from "zod";

const email = z.string().trim().toLowerCase().max(254).email("e-mail inválido");
const password = z
	.string()
	.min(12, "a senha precisa de pelo menos 12 caracteres")
	.max(128, "a senha pode ter no máximo 128 caracteres");
const token = z
	.string()
	.trim()
	.regex(/^[A-Za-z0-9_-]{43}$/, "token inválido");

export const esquemaCadastro = z.object({
	email,
	password,
	displayName: z
		.string()
		.trim()
		.min(2, "o nome precisa de pelo menos 2 caracteres")
		.max(32, "o nome pode ter no máximo 32 caracteres"),
	acceptTerms: z.literal(true, { message: "aceite os termos de uso" }),
	acceptPrivacy: z.literal(true, {
		message: "aceite a política de privacidade",
	}),
});

export const esquemaLogin = z.object({
	email,
	password: z.string().min(1, "informe a senha").max(128),
});

export const esquemaVerificacao = z.object({ token });
export const esquemaRecuperacao = z.object({ email });
export const esquemaRedefinicao = z.object({ token, password });

export function errosDeCampo(
	error: z.ZodError,
): { path: string; message: string }[] {
	return error.issues.map((issue) => ({
		path: issue.path.join("."),
		message: issue.message,
	}));
}
