//! O que aconteceu durante uma tacada. As regras decidem a partir daqui.

/// Relatório de uma tacada.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Events {
    /// Primeira bola que a branca tocou.
    pub first_hit: Option<u8>,
    /// Bolas encaçapadas, na ordem em que caíram.
    pub pocketed: Vec<u8>,
    /// Toques em tabelas e bicos, de todas as bolas.
    pub rails: u32,
    /// Alguma bola tocou tabela depois do primeiro contato da branca?
    pub rail_after_contact: bool,
    /// Choques entre bolas.
    pub ball_hits: u32,
    /// Bolas que tocaram tabela, na ordem do primeiro toque.
    pub railed: Vec<u8>,
    /// Bolas que passaram para trás da linha de saída, na ordem.
    pub crossed: Vec<u8>,
}

/// Inclui `id` na lista, se ainda não estiver nela.
pub(crate) fn note(list: &mut Vec<u8>, id: u8) {
    if !list.contains(&id) {
        list.push(id);
    }
}
