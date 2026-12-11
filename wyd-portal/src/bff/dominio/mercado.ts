// O domínio do mercado é dividido por responsabilidade em `mercado/`. Este arquivo
// continua sendo a porta de entrada: as rotas e componentes importam de
// `@/bff/dominio/mercado` como antes, e cada módulo só é carregado pela rota que o usa.
export * from "./mercado/anuncios";
export * from "./mercado/apresentacao";
export * from "./mercado/avaliacoes";
export * from "./mercado/carteira";
export * from "./mercado/disputas";
export * from "./mercado/leilao";
