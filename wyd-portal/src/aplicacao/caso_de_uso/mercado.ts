// O domínio do mercado é dividido por responsabilidade em `mercado/`. Este arquivo
// continua sendo a porta de entrada: as rotas e componentes importam de
// `@/aplicacao/caso_de_uso/mercado` como antes, e cada módulo só é carregado pela rota que o usa.
export * from "@/dominio/mercado";
export * from "./mercado/anuncios";
export * from "./mercado/fechamento";
export * from "./mercado/listagem";
export * from "./mercado/avaliacoes";
export * from "./mercado/carteira";
export * from "./mercado/disputas";
export * from "./mercado/leilao";
