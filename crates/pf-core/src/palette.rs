//! Paleta fechada + rampas. O índice 0 é sempre transparente; cores reais começam em 1.
//! Uma rampa é uma lista de índices do escuro para o claro. Rampas podem dividir
//! índices (economia de paleta), como fazem os artistas.

use crate::color::{dist_lab, hex, hue_diff, oklab, oklch, oklch_to_rgb, parse_hex, Rgb};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ramp {
    pub name: String,
    /// Índices da paleta, do mais escuro ao mais claro.
    pub idx: Vec<u8>,
    /// Colore uma trama (cota de malha, escamas, pelo): ali o pixel solto faz parte do desenho.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trama: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    /// `colors[0]` é o marcador de transparência e nunca é desenhado.
    pub colors: Vec<Rgb>,
    pub ramps: Vec<Ramp>,
}

impl Default for Palette {
    fn default() -> Self {
        Palette { colors: vec![[255, 0, 255]], ramps: vec![] }
    }
}

impl Palette {
    /// Cria a paleta com as cores dadas nos índices 1..=n e monta as rampas.
    pub fn from_colors(cols: &[Rgb]) -> Self {
        let mut p = Palette::default();
        p.colors.extend_from_slice(cols);
        p.build_ramps();
        p
    }

    /// Número de cores visíveis (sem o transparente).
    pub fn len(&self) -> usize {
        self.colors.len() - 1
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn rgb(&self, i: u8) -> Rgb {
        self.colors.get(i as usize).copied().unwrap_or([255, 0, 255])
    }

    pub fn luma(&self, i: u8) -> f32 {
        oklab(self.rgb(i))[0]
    }

    /// Índice visível mais próximo em Oklab. Devolve 0 só se a paleta estiver vazia.
    pub fn nearest(&self, c: Rgb) -> u8 {
        self.nearest_lab(oklab(c))
    }

    pub fn nearest_lab(&self, l: [f32; 3]) -> u8 {
        let mut best = (f32::MAX, 0u8);
        for (i, &c) in self.colors.iter().enumerate().skip(1) {
            let d = dist_lab(oklab(c), l);
            if d < best.0 {
                best = (d, i as u8);
            }
        }
        best.1
    }

    /// Garante a cor na paleta (reusa se já existir algo a menos de `tol`), devolvendo o índice.
    pub fn ensure(&mut self, c: Rgb, tol: f32) -> u8 {
        let n = self.nearest(c);
        if n != 0 && dist_lab(oklab(self.rgb(n)), oklab(c)) <= tol {
            return n;
        }
        if self.colors.len() >= 256 {
            return n;
        }
        self.colors.push(c);
        (self.colors.len() - 1) as u8
    }

    /// Acrescenta uma rampa a partir de cores (escuro → claro), reusando índices próximos.
    pub fn add_ramp(&mut self, name: &str, cols: &[Rgb], tol: f32) -> usize {
        let mut idx: Vec<u8> = vec![];
        for &c in cols {
            let i = self.ensure(c, tol);
            if idx.last() != Some(&i) {
                idx.push(i);
            }
        }
        if let Some(k) = self.ramps.iter().position(|r| r.name == name) {
            self.ramps[k].idx = idx;
            return k;
        }
        self.ramps.push(Ramp { name: name.into(), idx, trama: false });
        self.ramps.len() - 1
    }

    pub fn ramp(&self, name: &str) -> Option<&Ramp> {
        self.ramps.iter().find(|r| r.name == name)
    }

    /// Rampa que melhor contém o índice (a mais longa entre as que o têm).
    pub fn ramp_of(&self, i: u8) -> Option<usize> {
        let mut best: Option<(usize, usize)> = None;
        for (k, r) in self.ramps.iter().enumerate() {
            if r.idx.contains(&i) && best.is_none_or(|b| r.idx.len() > b.0) {
                best = Some((r.idx.len(), k));
            }
        }
        best.map(|b| b.1)
    }

    /// Sobe (+) ou desce (-) `steps` degraus na rampa. Nunca cria cor nova.
    pub fn shift(&self, i: u8, ramp: Option<usize>, steps: i32) -> u8 {
        if i == 0 || steps == 0 {
            return i;
        }
        let Some(k) = ramp.or_else(|| self.ramp_of(i)) else { return i };
        let r = &self.ramps[k].idx;
        let Some(p) = r.iter().position(|&v| v == i) else { return i };
        r[(p as i32 + steps).clamp(0, r.len() as i32 - 1) as usize]
    }

    /// Cor da rampa para um tom contínuo 0..1.
    pub fn tone(&self, ramp: usize, t: f32) -> u8 {
        let r = &self.ramps[ramp].idx;
        r[((t.clamp(0.0, 0.9999)) * r.len() as f32) as usize]
    }

    /// Clarão de dano: para cada cor, a que ela vira no quadro do impacto. O corpo sobe para branco e
    /// cinza-claro, guardando o claro-escuro; o contorno fica. Garante essas duas cores na paleta.
    pub fn clarao(&mut self) -> [u8; 256] {
        let (branco, claro) = (self.ensure([255, 255, 255], 0.05), self.ensure([200, 214, 228], 0.06));
        std::array::from_fn(|i| {
            let i = i as u8;
            if i == 0 || i as usize >= self.colors.len() {
                return i;
            }
            // Altura na rampa em que a cor aparece mais alta.
            let t = self.ramps.iter().filter(|r| r.idx.len() > 2).filter_map(|r| Some(r.idx.iter().position(|&k| k == i)? as f32 / (r.idx.len() - 1) as f32)).reduce(f32::max);
            match (t, self.luma(i)) {
                (Some(t), l) if t < 0.01 && l < 0.50 => i,
                (None, l) if l < 0.34 => i,
                (Some(t), _) if t < 0.45 => claro,
                (None, l) if l < 0.60 => claro,
                _ => branco,
            }
        })
    }

    /// Organiza as cores em rampas: encadeia cada cor à próxima mais clara de matiz
    /// compatível, aceitando a variação de matiz típica de pixel art. Neutros escuros
    /// e claros podem ser compartilhados por várias rampas.
    pub fn build_ramps(&mut self) {
        let n = self.colors.len();
        self.ramps.clear();
        if n <= 1 {
            return;
        }
        let lch: Vec<[f32; 3]> = self.colors.iter().map(|&c| oklch(c)).collect();
        let mut order: Vec<usize> = (1..n).collect();
        order.sort_by(|&a, &b| lch[a][0].total_cmp(&lch[b][0]));
        // Custo de ligar a (escuro) a b (claro): salto de luz + desvio de matiz pesado pelo croma.
        let cost = |a: usize, b: usize| -> f32 {
            let dl = lch[b][0] - lch[a][0];
            if dl < 0.015 {
                return f32::MAX;
            }
            let (ca, cb) = (lch[a][1], lch[b][1]);
            let dh = hue_diff(lch[a][2], lch[b][2]).abs();
            // Sombra neutra de cor viva é natural; sombra mais viva que a luz, não.
            dl + (dh / 60.0) * ((ca * cb).sqrt() / 0.04).min(2.0) * 0.45 + (ca - cb).max(0.0) * 4.5 + (cb - ca).max(0.0) * 1.2
        };
        // Cada cor escolhe a melhor sucessora; cores sem antecessora iniciam rampas.
        let mut next: Vec<Option<usize>> = vec![None; n];
        for (k, &a) in order.iter().enumerate() {
            let mut best = (0.62, None);
            for &b in &order[k + 1..] {
                let c = cost(a, b);
                if c < best.0 {
                    best = (c, Some(b));
                }
            }
            next[a] = best.1;
        }
        let mut has_prev = vec![false; n];
        for a in 1..n {
            if let Some(b) = next[a] {
                has_prev[b] = true;
            }
        }
        for &a in &order {
            if has_prev[a] {
                continue;
            }
            let mut idx = vec![a as u8];
            let mut cur = a;
            while let Some(b) = next[cur] {
                idx.push(b as u8);
                cur = b;
            }
            // Prolonga para o escuro com a cor escura mais compatível, para haver sombra.
            loop {
                let first = idx[0] as usize;
                let mut best = (0.55, None);
                for &d in &order {
                    if lch[d][0] < lch[first][0] - 0.015 && !idx.contains(&(d as u8)) {
                        let c = cost(d, first);
                        if c < best.0 {
                            best = (c, Some(d));
                        }
                    }
                }
                match best.1 {
                    Some(d) => idx.insert(0, d as u8),
                    None => break,
                }
            }
            let mid = idx[idx.len() / 2] as usize;
            let name = format!("{}{}", hue_name(lch[mid]), self.ramps.len() + 1);
            self.ramps.push(Ramp { name, idx, trama: false });
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "colors": self.colors.iter().skip(1).map(|&c| hex(c)).collect::<Vec<_>>(),
            "ramps": self.ramps,
            "nota": "indices comecam em 1; 0 = transparente; rampas do escuro ao claro"
        })
    }

    /// Marca as rampas que colorem uma trama.
    pub fn com_trama<'a>(mut self, nomes: impl Iterator<Item = &'a str>) -> Self {
        for n in nomes {
            self.ramps.iter_mut().filter(|r| r.name == n).for_each(|r| r.trama = true);
        }
        self
    }

    pub fn from_json(v: &serde_json::Value) -> Result<Self, String> {
        let mut p = Palette::default();
        for c in v.get("colors").and_then(|c| c.as_array()).ok_or("paleta sem 'colors'")? {
            let s = c.as_str().ok_or("cor deve ser string #rrggbb")?;
            p.colors.push(parse_hex(s).ok_or_else(|| format!("cor invalida: {s}"))?);
        }
        if p.colors.len() > 256 {
            return Err("paleta com mais de 255 cores".into());
        }
        match v.get("ramps") {
            Some(r) if !r.is_null() => {
                p.ramps = serde_json::from_value(r.clone()).map_err(|e| e.to_string())?;
                for r in &p.ramps {
                    if r.idx.is_empty() || r.idx.iter().any(|&i| i == 0 || i as usize >= p.colors.len()) {
                        return Err(format!("rampa '{}' vazia ou com indice fora da paleta", r.name));
                    }
                }
            }
            _ => p.build_ramps(),
        }
        Ok(p)
    }
}

fn hue_name(c: [f32; 3]) -> &'static str {
    if c[1] < 0.02 {
        return "neutro";
    }
    match c[2] as u32 {
        0..=19 | 345..=360 => "rosa",
        20..=44 => "vermelho",
        45..=74 => "laranja",
        75..=114 => "amarelo",
        115..=164 => "verde",
        165..=214 => "ciano",
        215..=284 => "azul",
        _ => "roxo",
    }
}

/// Gera uma rampa com variação de matiz: a sombra puxa para `shadow_hue` e a luz para
/// `light_hue`, com a saturação máxima no meio (nunca só escurecer/clarear a mesma cor).
pub fn hue_shifted_ramp(base: Rgb, n: usize, shadow_hue: f32, light_hue: f32, max_shift: f32) -> Vec<Rgb> {
    let [l, c, h] = oklch(base);
    let n = n.max(2);
    (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32 * 2.0 - 1.0; // -1 sombra .. +1 luz
            let li = if t < 0.0 { l + t * (l - 0.13).max(0.05) } else { l + t * (0.96 - l).max(0.05) };
            let target = if t < 0.0 { shadow_hue } else { light_hue };
            let dh = hue_diff(h, target).clamp(-max_shift, max_shift) * t.abs();
            let ci = c * (1.0 - 0.55 * t.abs().powf(1.6));
            oklch_to_rgb(li, ci, h + dh)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mago() -> Palette {
        let h = ["#0f0c16", "#181730", "#312c53", "#3d3f52", "#4d7588", "#a5c8a2", "#fbf6e4", "#29151e", "#4f2c27", "#794633", "#75755e", "#735e6e", "#ca5349", "#e4813a", "#ecaa44", "#f6d965"];
        Palette::from_colors(&h.map(|s| parse_hex(s).unwrap()))
    }

    #[test]
    fn rampas_sobem_em_luz_e_cobrem_tudo() {
        let p = mago();
        for r in &p.ramps {
            for w in r.idx.windows(2) {
                assert!(p.luma(w[0]) < p.luma(w[1]), "rampa {} fora de ordem", r.name);
            }
        }
        for i in 1..=p.len() as u8 {
            assert!(p.ramp_of(i).is_some(), "cor {i} sem rampa");
        }
    }

    #[test]
    fn deslocar_na_rampa_nunca_sai_da_paleta() {
        let p = mago();
        for i in 1..=p.len() as u8 {
            for s in -9..=9 {
                let j = p.shift(i, None, s);
                assert!(j >= 1 && (j as usize) < p.colors.len());
            }
        }
        assert_eq!(p.shift(0, None, 3), 0);
    }

    #[test]
    fn json_ida_e_volta() {
        let p = mago();
        assert_eq!(Palette::from_json(&p.to_json()).unwrap(), p);
        assert!(Palette::from_json(&serde_json::json!({"colors":["#xyz"]})).is_err());
    }
}
