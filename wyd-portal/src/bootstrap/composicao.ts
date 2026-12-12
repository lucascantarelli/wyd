import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export function criarComposicao() {
	return {
		leitura: new GatewayLeitura(),
	};
}
