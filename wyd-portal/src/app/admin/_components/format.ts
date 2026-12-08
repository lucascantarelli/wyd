/** Formata crédito e preço no padrão pt-BR usado pelo portal inteiro. */
export function money(value: string | number) {
  return new Intl.NumberFormat("pt-BR").format(Number(value));
}
