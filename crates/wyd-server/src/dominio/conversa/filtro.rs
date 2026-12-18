//! Filtro básico de termos do chat: substitui ocorrências por `*` do mesmo tamanho.

/// Substitui termos da lista por `*` preservando o número de bytes.
///
/// A comparação ignora caixa apenas em ASCII; bytes CP1252 fora de ASCII são
/// comparados como estão. O texto original não é alterado.
#[must_use]
pub fn filtrar(texto: &[u8], termos: &[Vec<u8>]) -> Vec<u8> {
    let mut saida = Vec::with_capacity(texto.len());
    let mut indice = 0;
    while indice < texto.len() {
        let achado = termos.iter().find(|termo| {
            !termo.is_empty()
                && indice + termo.len() <= texto.len()
                && texto[indice..indice + termo.len()].eq_ignore_ascii_case(termo)
        });
        match achado {
            Some(termo) => {
                saida.extend(std::iter::repeat_n(b'*', termo.len()));
                indice += termo.len();
            }
            None => {
                saida.push(texto[indice]);
                indice += 1;
            }
        }
    }
    saida
}
