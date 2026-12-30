//! Sorteio reproduzível: a mesma semente dá sempre a mesma arrumação.

/// Gerador SplitMix64. A semente vem de fora; em partidas online, do servidor.
#[derive(Clone, Debug)]
pub struct Draw(u64);

impl Draw {
    /// Começa de uma semente.
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Inteiro de 0 a `limit - 1`.
    pub fn below(&mut self, limit: usize) -> usize {
        ((u128::from(self.next()) * limit as u128) >> 64) as usize
    }

    /// Cara ou coroa.
    pub fn coin(&mut self) -> bool {
        self.below(2) == 0
    }

    /// Embaralha a lista.
    pub fn shuffle(&mut self, list: &mut [u8]) {
        for i in (1..list.len()).rev() {
            list.swap(i, self.below(i + 1));
        }
    }
}
