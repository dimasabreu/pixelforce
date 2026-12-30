//! Jeito curto de escrever receitas de criatura: cada chamada põe uma massa, um olho ou uma medida.

use super::{Bicho, Olho, Parte, Risco, Zona};

pub struct Obra(pub Bicho);

fn textos(l: &[(&str, &str)]) -> impl Iterator<Item = (String, String)> {
    l.iter().map(|x| (x.0.to_string(), x.1.to_string())).collect::<Vec<_>>().into_iter()
}

impl Obra {
    pub fn nova(nome: &str, plano: &str) -> Obra {
        Obra(Bicho { nome: nome.into(), plano: plano.into(), ..Default::default() })
    }
    pub fn med(&mut self, l: &[(&str, f32)]) {
        self.0.medidas.extend(l.iter().map(|x| (x.0.to_string(), x.1)));
    }
    pub fn cores(&mut self, l: &[(&str, &str)]) {
        self.0.cores.extend(textos(l));
    }
    pub fn acoes(&mut self, l: &[(&str, &str)]) {
        self.0.acoes.extend(textos(l));
    }
    pub fn por(&mut self, p: Parte) -> &mut Parte {
        self.0.partes.push(p);
        self.0.partes.last_mut().expect("acabou de entrar")
    }
    /// Parte com nome, tipo, ossos separados por espaço e cor; osso com _l ganha o par do outro lado.
    fn nova_parte(&mut self, nome: &str, tipo: &str, ossos: &str, cor: &str) -> &mut Parte {
        self.por(Parte { nome: nome.into(), tipo: tipo.into(), ossos: ossos.split(' ').map(String::from).collect(), cor: cor.into(), espelha: ossos.contains("_l"), ..Default::default() })
    }
    pub fn bola(&mut self, nome: &str, osso: &str, cor: &str, centro: [f32; 3], tamanho: [f32; 3]) -> &mut Parte {
        let p = self.nova_parte(nome, "bola", osso, cor);
        (p.centro, p.tamanho) = (centro, tamanho);
        p
    }
    pub fn caixa(&mut self, nome: &str, osso: &str, cor: &str, centro: [f32; 3], tamanho: [f32; 3]) -> &mut Parte {
        let p = self.bola(nome, osso, cor, centro, tamanho);
        (p.tipo, p.quina, p.funde) = ("caixa".into(), 8.0, false);
        p
    }
    /// Tubo ao longo dos ossos.
    pub fn tubo(&mut self, nome: &str, ossos: &str, cor: &str, perfil: &[[f32; 3]]) -> &mut Parte {
        let p = self.nova_parte(nome, "tubo", ossos, cor);
        p.perfil = perfil.to_vec();
        p
    }
    /// Tubo por uma linha própria, presa a um osso.
    pub fn via(&mut self, nome: &str, osso: &str, cor: &str, caminho: &[[f32; 3]], perfil: &[[f32; 3]]) -> &mut Parte {
        let p = self.tubo(nome, osso, cor, perfil);
        p.caminho = caminho.to_vec();
        p
    }
    /// Fileira de pontas numa linha presa a um osso. `gira[0]` deita para trás, `gira[2]` abre para o lado.
    #[allow(clippy::too_many_arguments)]
    pub fn pontas(&mut self, nome: &str, osso: &str, cor: &str, n: usize, caminho: &[[f32; 3]], perfil: &[[f32; 3]], gira: [f32; 3]) -> &mut Parte {
        let p = self.via(nome, osso, cor, caminho, perfil);
        (p.tipo, p.n, p.gira) = ("pontas".into(), n, gira);
        p
    }
    /// Anel de pontas em volta do osso.
    #[allow(clippy::too_many_arguments)]
    pub fn coroa(&mut self, nome: &str, osso: &str, cor: &str, n: usize, centro: [f32; 3], tamanho: [f32; 3], perfil: &[[f32; 3]], gira: [f32; 3]) -> &mut Parte {
        let p = self.bola(nome, osso, cor, centro, tamanho);
        (p.tipo, p.n, p.gira, p.perfil) = ("coroa".into(), n, gira, perfil.to_vec());
        p
    }
    /// Pano da asa, dos dois lados; `centro` é onde ele prende no osso do corpo.
    pub fn asa(&mut self, tipo: &str, cor: &str, corpo: &str, centro: [f32; 3]) -> &mut Parte {
        let p = self.nova_parte("asa", tipo, &format!("asa1_l asa2_l dedo1_l dedo2_l dedo3_l {corpo}"), cor);
        (p.centro, p.fino) = (centro, true);
        p
    }
    pub fn olho(&mut self, osso: &str, em: [f32; 3], olha: [f32; 3], tamanho: [f32; 2], tipo: &str) -> &mut Olho {
        self.0.olhos.push(Olho { osso: osso.into(), em, olha, tamanho, tipo: tipo.into(), ..Default::default() });
        self.0.olhos.last_mut().expect("acabou de entrar")
    }
    pub fn risco(&mut self, osso: &str, cor: &str, tom: i32, pontos: &[[f32; 3]]) -> &mut Risco {
        self.0.riscos.push(Risco { osso: osso.into(), cor: cor.into(), tom, pontos: pontos.to_vec(), ..Default::default() });
        self.0.riscos.last_mut().expect("acabou de entrar")
    }
}

impl Parte {
    /// Faz a do outro lado.
    pub fn par(&mut self) -> &mut Parte {
        self.espelha = true;
        self
    }
    /// Peça encaixada, com emenda à vista: chifre, casco, nariz.
    pub fn seca(&mut self) -> &mut Parte {
        self.funde = false;
        self
    }
    /// Pinta um pedaço: de que lado, quanto da volta e que trecho.
    pub fn zona(&mut self, cor: &str, lado: &str, ate: f32, trecho: [f32; 2]) -> &mut Parte {
        self.zonas.push(Zona { cor: cor.into(), lado: lado.into(), ate, trecho, ..Default::default() });
        self
    }
    /// A mesma coisa com a borda em dentes de pelo.
    pub fn pelo(&mut self, cor: &str, lado: &str, ate: f32, trecho: [f32; 2], dente: f32) -> &mut Parte {
        self.zonas.push(Zona { cor: cor.into(), lado: lado.into(), ate, trecho, dente, ..Default::default() });
        self
    }
    pub fn listras(&mut self, cor: &str, lado: &str, ate: f32, trecho: [f32; 2], listras: f32, cheio: f32) -> &mut Parte {
        self.zonas.push(Zona { cor: cor.into(), lado: lado.into(), ate, trecho, listras, cheio, ..Default::default() });
        self
    }
    pub fn manchas(&mut self, cor: &str, lado: &str, ate: f32, manchas: usize, raio: f32) -> &mut Parte {
        self.zonas.push(Zona { cor: cor.into(), lado: lado.into(), ate, manchas, raio, ..Default::default() });
        self
    }
}
