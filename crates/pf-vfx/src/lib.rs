//! Efeitos de skill desenhados pixel a pixel com índices de paleta.
use pf_core::{Anim, Palette, Res, Sprite};

mod base;
mod chama;
mod corte;
mod efeitos;
mod orbe;
mod pincel;
mod rampas;
mod tiro;

#[derive(Clone, Debug)]
pub struct FxOpt {
    /// Lado do quadro em pixels nativos.
    pub size: usize,
    pub frames: Option<usize>,
    pub seed: u32,
    /// Tinge o efeito: nome de um elemento, ou de uma rampa que já está na paleta. `None` = a cor própria dele.
    pub rampa: Option<String>,
    /// Para onde vão o projétil e o golpe, em graus na tela: 0 = direita, 90 = baixo, 180 = esquerda, 270 = cima.
    pub giro: f32,
}
/// O efeito tem lado? O projétil voa e o golpe corta para uma direção; explosão e aura são iguais de todo lado.
pub fn tem_direcao(nome: &str) -> bool {
    let base = TINGIDOS.iter().find(|t| t.0 == nome).map_or(nome, |t| t.1);
    base.ends_with("_projetil") || matches!(base, "estocada" | "corte_horizontal" | "corte_diagonal")
}
impl Default for FxOpt {
    fn default() -> Self {
        FxOpt { size: 88, frames: None, seed: 7, rampa: None, giro: 0.0 }
    }
}

/// (nome, descrição) de todos os efeitos.
pub fn names() -> Vec<(&'static str, &'static str)> {
    efeitos::TABELA.iter().map(|d| (d.nome, d.desc)).collect()
}

/// Elemento (rampa) usado por um efeito, para quem precisa montar a paleta antes.
pub fn element_of(nome: &str) -> Option<&'static str> {
    efeitos::TABELA.iter().find(|d| d.nome == nome).map(|d| d.rampa)
}

/// Magias feitas de um efeito tingido: (nome, efeito de base, elemento da cor, descrição).
pub const TINGIDOS: [(&str, &str, &str, &str); 16] = [
    ("arcano_conjurar", "raio_conjurar", "arcano", "fios de energia alimentam o orbe arcano"),
    ("veneno_conjurar", "fogo_conjurar", "veneno", "gotas tóxicas se juntam e borbulham na mão"),
    ("veneno_projetil", "arcano_projetil", "veneno", "bolha tóxica em espiral, em voo"),
    ("veneno_impacto", "fogo_impacto", "veneno", "estouro tóxico que vira nuvem verde"),
    ("sombra_conjurar", "raio_conjurar", "sombra", "fios escuros alimentam uma esfera de sombra"),
    ("sombra_projetil", "fogo_projetil", "sombra", "chama sombria, em voo"),
    ("sombra_impacto", "arcano_impacto", "sombra", "estouro sombrio com pétalas que se partem"),
    ("sagrado_conjurar", "gelo_conjurar", "sagrado", "lascas de luz se juntam num cristal dourado"),
    ("sagrado_projetil", "raio_projetil", "sagrado", "lança de luz, em voo"),
    ("sagrado_impacto", "raio_impacto", "sagrado", "coluna de luz que desce do céu"),
    ("agua_conjurar", "fogo_conjurar", "agua", "gotas se juntam numa bolha d'água"),
    ("agua_projetil", "arcano_projetil", "agua", "jato d'água em espiral, em voo"),
    ("agua_impacto", "fogo_impacto", "agua", "estouro de água e espuma"),
    ("terra_conjurar", "gelo_conjurar", "terra", "lascas de pedra se juntam numa rocha"),
    ("terra_projetil", "gelo_projetil", "terra", "estaca de pedra, em voo"),
    ("terra_impacto", "gelo_impacto", "terra", "estacas de pedra brotam do chão e se quebram"),
];

/// Nomes dos elementos que servem de cor.
pub fn elementos() -> Vec<&'static str> {
    rampas::RAMPAS.iter().map(|r| r.0).collect()
}

/// Nome do elemento, aceitando acento, sinônimo e inglês.
pub fn elemento(nome: &str) -> Option<&'static str> {
    rampas::canonico(nome)
}

/// Rampa de efeito numa cor qualquer, do escuro ao claro.
pub fn rampa_da_cor(c: pf_core::color::Rgb) -> Vec<pf_core::color::Rgb> {
    rampas::da_cor(c)
}

/// Garante na paleta a rampa do elemento ("fogo", "gelo", "raio", "aura", "arcano",
/// "fumaca", "aco") e devolve o índice da rampa. Reusa cores próximas já existentes.
pub fn ensure_ramp(pal: &mut Palette, elemento: &str) -> Res<usize> {
    rampas::garantir(pal, elemento)
}

/// Gera um efeito completo como animação.
pub fn render(nome: &str, pal: &mut Palette, opt: &FxOpt) -> Res<Anim> {
    efeitos::render(nome, pal, opt)
}

/// Chama viva centrada na base (cx, cy). `fase` 0..1 fecha loop. `raio` em pixels.
/// O halo só ocupa pixels ainda transparentes (fica atrás do personagem).
pub fn draw_flame(out: &mut Sprite, ramp: &[u8], cx: f32, cy: f32, raio: f32, fase: f32, seed: u32) {
    chama::chama(out, ramp, cx, cy, raio, fase, seed, 1.0);
}

/// Orbe de energia centrado em (cx, cy). `fase` 0..1 fecha loop.
pub fn draw_orb(out: &mut Sprite, ramp: &[u8], cx: f32, cy: f32, raio: f32, fase: f32, seed: u32) {
    orbe::orbe(out, ramp, cx, cy, raio, fase, seed);
}

/// Rastro (smear) de golpe: `trilha` tem (base, ponta) da lâmina, do instante mais antigo
/// ao mais novo, em pixels. Desenha uma lua crescente que afina no lado antigo.
pub fn draw_slash(out: &mut Sprite, ramp: &[u8], trilha: &[([f32; 2], [f32; 2])]) {
    corte::corte(out, ramp, trilha);
}

/// O mesmo rastro numa camada `w`x`h` só dele, com a profundidade de cada pixel, para o corpo poder
/// passar na frente. `fundo`: (z da base, z da ponta) de cada ponto da trilha.
pub fn slash_com_fundo(w: usize, h: usize, ramp: &[u8], trilha: &[([f32; 2], [f32; 2])], fundo: &[[f32; 2]]) -> Option<(Sprite, Vec<f32>)> {
    corte::com_fundo(w, h, ramp, trilha, fundo)
}

/// Riscos finos de vento, para a arma sem corte. Mesmos dados de `slash_com_fundo`.
pub fn whoosh_com_fundo(w: usize, h: usize, ramp: &[u8], trilha: &[([f32; 2], [f32; 2])], fundo: &[[f32; 2]]) -> Option<(Sprite, Vec<f32>)> {
    corte::vento(w, h, ramp, trilha, fundo)
}

/// Clarão na boca de uma arma de fogo: a língua segue `rumo` (direção do cano na tela; curto quando ele aponta para
/// quem olha) e se abre em pontas. `depois`: o quadro seguinte, em que só resta fumaça.
pub fn draw_shot(out: &mut Sprite, ramp: &[u8], cx: f32, cy: f32, raio: f32, rumo: [f32; 2], depois: bool) {
    tiro::disparo(out, ramp, cx, cy, raio, rumo, depois);
}

/// Risco reto de estocada, de `a` até `b` (cada um com a sua profundidade), com até `meia` px para cada lado.
pub fn risco_com_fundo(w: usize, h: usize, ramp: &[u8], a: ([f32; 2], f32), b: ([f32; 2], f32), meia: f32) -> Option<(Sprite, Vec<f32>)> {
    corte::risco(w, h, ramp, a, b, meia)
}
