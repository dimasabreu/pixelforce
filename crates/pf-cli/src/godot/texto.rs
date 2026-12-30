//! Leitor do formato de texto da Godot (.tscn, .tres, project.godot). Segue o `VariantParser`
//! da 4.3: aceita o que a engine aceita e recusa o que ela recusa, sempre dizendo a linha.

use pf_core::Res;

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Nulo,
    Bool(bool),
    Int(i64),
    Real(f64),
    Texto(String),
    /// `&"nome"`
    Nome(String),
    Caminho(String),
    Lista(Vec<Val>),
    Dic(Vec<(Val, Val)>),
    /// `Vector2(..)`, `Rect2(..)`, `Color(..)` e as listas compactas de números.
    Num(&'static str, Vec<f64>),
    Textos(Vec<String>),
    Bytes(Vec<u8>),
    Sub(String),
    Ext(String),
    /// `Object(InputEventKey, "keycode": 0, ...)`, só aparece em project.godot.
    Objeto(String, Vec<(Val, Val)>),
}

impl Val {
    pub fn texto(&self) -> Option<&str> {
        match self {
            Val::Texto(s) | Val::Nome(s) | Val::Caminho(s) => Some(s),
            _ => None,
        }
    }

    pub fn numero(&self) -> Option<f64> {
        match self {
            Val::Int(i) => Some(*i as f64),
            Val::Real(r) => Some(*r),
            _ => None,
        }
    }

    pub fn nums(&self, tipo: &str) -> Option<&[f64]> {
        match self {
            Val::Num(t, v) if *t == tipo => Some(v),
            _ => None,
        }
    }

    pub fn campo(&self, nome: &str) -> Option<&Val> {
        match self {
            Val::Dic(d) => d.iter().find(|(k, _)| k.texto() == Some(nome)).map(|x| &x.1),
            _ => None,
        }
    }

    /// Nome do tipo como a Godot o chama.
    pub fn tipo(&self) -> &str {
        match self {
            Val::Nulo => "null",
            Val::Bool(_) => "bool",
            Val::Int(_) => "int",
            Val::Real(_) => "float",
            Val::Texto(_) => "String",
            Val::Nome(_) => "StringName",
            Val::Caminho(_) => "NodePath",
            Val::Lista(_) => "Array",
            Val::Dic(_) => "Dictionary",
            Val::Num(t, _) => t,
            Val::Textos(_) => "PackedStringArray",
            Val::Bytes(_) => "PackedByteArray",
            Val::Sub(_) => "SubResource",
            Val::Ext(_) => "ExtResource",
            Val::Objeto(..) => "Object",
        }
    }

    /// Visita este valor e todos os que estão dentro dele.
    pub fn visitar(&self, f: &mut dyn FnMut(&Val)) {
        f(self);
        match self {
            Val::Lista(a) => a.iter().for_each(|x| x.visitar(f)),
            Val::Dic(d) | Val::Objeto(_, d) => d.iter().for_each(|(k, v)| {
                k.visitar(f);
                v.visitar(f);
            }),
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Bloco {
    pub nome: String,
    pub campos: Vec<(String, Val)>,
    pub props: Vec<(String, Val, usize)>,
    pub linha: usize,
}

impl Bloco {
    pub fn campo(&self, nome: &str) -> Option<&Val> {
        self.campos.iter().find(|c| c.0 == nome).map(|c| &c.1)
    }

    pub fn campo_texto(&self, nome: &str) -> Option<&str> {
        self.campo(nome).and_then(Val::texto)
    }

    /// Último valor dado à propriedade, que é o que vale na engine.
    pub fn prop(&self, nome: &str) -> Option<&Val> {
        self.props.iter().rev().find(|p| p.0 == nome).map(|p| &p.1)
    }
}

/// Construtores de tamanho fixo e as listas compactas (0 = qualquer; n < 0 = múltiplo de n).
const FIXOS: &[(&str, i32)] = &[
    ("Vector2", 2),
    ("Vector2i", 2),
    ("Rect2", 4),
    ("Rect2i", 4),
    ("Vector3", 3),
    ("Vector3i", 3),
    ("Vector4", 4),
    ("Vector4i", 4),
    ("Transform2D", 6),
    ("Plane", 4),
    ("Quaternion", 4),
    ("AABB", 6),
    ("Basis", 9),
    ("Transform3D", 12),
    ("Projection", 16),
    ("Color", 4),
    ("PackedInt32Array", 0),
    ("PackedInt64Array", 0),
    ("PackedFloat32Array", 0),
    ("PackedFloat64Array", 0),
    ("PackedVector2Array", -2),
    ("PackedVector3Array", -3),
    ("PackedVector4Array", -4),
    ("PackedColorArray", -4),
];

#[derive(Debug, Clone, PartialEq)]
enum Tk {
    Fim,
    P(char),
    Id(String),
    Int(i64),
    Real(f64),
    Texto(String),
    Nome(String),
    Cor(String),
}

struct Leitor<'a> {
    t: &'a [u8],
    i: usize,
    linha: usize,
}

impl Leitor<'_> {
    fn erro<T>(&self, m: impl std::fmt::Display) -> Res<T> {
        Err(format!("linha {}: {m}", self.linha))
    }

    fn atual(&self) -> u8 {
        self.t.get(self.i).copied().unwrap_or(0)
    }

    fn token(&mut self) -> Res<Tk> {
        loop {
            let c = self.atual();
            if self.i >= self.t.len() || c == 0 {
                return Ok(Tk::Fim);
            }
            match c {
                b'\n' => {
                    self.linha += 1;
                    self.i += 1;
                }
                b'{' | b'}' | b'[' | b']' | b'(' | b')' | b':' | b',' | b'.' | b'=' => {
                    self.i += 1;
                    return Ok(Tk::P(c as char));
                }
                b';' => {
                    while self.i < self.t.len() && self.atual() != b'\n' {
                        self.i += 1;
                    }
                }
                b'#' => {
                    let ini = self.i;
                    self.i += 1;
                    while self.atual().is_ascii_hexdigit() {
                        self.i += 1;
                    }
                    return Ok(Tk::Cor(String::from_utf8_lossy(&self.t[ini..self.i]).into_owned()));
                }
                b'&' | b'@' => {
                    self.i += 1;
                    if self.atual() != b'"' {
                        return self.erro("esperava aspas depois de &");
                    }
                    return Ok(Tk::Nome(self.texto()?));
                }
                b'"' => return Ok(Tk::Texto(self.texto()?)),
                b'-' | b'0'..=b'9' => return self.numero(),
                _ if c <= 32 => self.i += 1,
                _ if c.is_ascii_alphabetic() || c == b'_' => {
                    let ini = self.i;
                    while self.atual().is_ascii_alphanumeric() || self.atual() == b'_' {
                        self.i += 1;
                    }
                    return Ok(Tk::Id(String::from_utf8_lossy(&self.t[ini..self.i]).into_owned()));
                }
                _ => return self.erro(format!("caractere inesperado {:?}", c as char)),
            }
        }
    }

    fn numero(&mut self) -> Res<Tk> {
        let ini = self.i;
        self.i += (self.atual() == b'-') as usize;
        let mut real = false;
        while self.atual().is_ascii_digit() {
            self.i += 1;
        }
        if self.atual() == b'.' {
            real = true;
            self.i += 1;
            while self.atual().is_ascii_digit() {
                self.i += 1;
            }
        }
        if self.atual() == b'e' {
            real = true;
            self.i += 1;
            self.i += matches!(self.atual(), b'-' | b'+') as usize;
            while self.atual().is_ascii_digit() {
                self.i += 1;
            }
        }
        let s = String::from_utf8_lossy(&self.t[ini..self.i]).into_owned();
        if real {
            s.parse().map(Tk::Real).or_else(|_| self.erro(format!("número inválido {s:?}")))
        } else {
            s.parse().map(Tk::Int).or_else(|_| self.erro(format!("número inválido {s:?}")))
        }
    }

    /// Texto entre aspas, com os mesmos escapes da engine. `self.i` está nas aspas de abertura.
    fn texto(&mut self) -> Res<String> {
        self.i += 1;
        let mut o: Vec<u8> = vec![];
        loop {
            if self.i >= self.t.len() {
                return self.erro("texto sem aspas de fechamento");
            }
            let c = self.atual();
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let n = self.atual();
                    self.i += 1;
                    let ch = match n {
                        b'b' => '\u{8}',
                        b't' => '\t',
                        b'n' => '\n',
                        b'f' => '\u{c}',
                        b'r' => '\r',
                        b'u' | b'U' => {
                            let q = if n == b'u' { 4 } else { 6 };
                            let h = self.t.get(self.i..self.i + q).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok());
                            self.i += q;
                            match h.and_then(char::from_u32) {
                                Some(c) => c,
                                None => return self.erro("escape \\u inválido"),
                            }
                        }
                        0 => return self.erro("texto sem aspas de fechamento"),
                        _ => {
                            o.push(n);
                            continue;
                        }
                    };
                    o.extend(ch.to_string().as_bytes());
                }
                _ => {
                    self.linha += (c == b'\n') as usize;
                    o.push(c);
                }
            }
        }
        String::from_utf8(o).or_else(|_| self.erro("texto não é UTF-8"))
    }

    fn espera(&mut self, c: char) -> Res<()> {
        match self.token()? {
            Tk::P(x) if x == c => Ok(()),
            t => self.erro(format!("esperava '{c}', veio {t:?}")),
        }
    }

    fn valor(&mut self, tk: Tk) -> Res<Val> {
        Ok(match tk {
            Tk::Int(i) => Val::Int(i),
            Tk::Real(r) => Val::Real(r),
            Tk::Texto(s) => Val::Texto(s),
            Tk::Nome(s) => Val::Nome(s),
            Tk::Cor(s) => match pf_core::color::parse_hex(&s) {
                Some(c) => Val::Num("Color", c.iter().map(|&v| v as f64 / 255.0).chain([1.0]).collect()),
                None => return self.erro(format!("cor inválida {s}")),
            },
            Tk::P('[') => Val::Lista(self.lista()?),
            Tk::P('{') => Val::Dic(self.dic()?),
            Tk::Id(id) => return self.nomeado(&id),
            t => return self.erro(format!("esperava um valor, veio {t:?}")),
        })
    }

    fn nomeado(&mut self, id: &str) -> Res<Val> {
        if let Some(&(nome, n)) = FIXOS.iter().find(|f| f.0 == id) {
            let v = self.numeros()?;
            let certo = match n {
                0 => true,
                n if n > 0 => v.len() == n as usize,
                n => v.len() % n.unsigned_abs() as usize == 0,
            };
            return if certo { Ok(Val::Num(nome, v)) } else { self.erro(format!("{id} com {} números", v.len())) };
        }
        Ok(match id {
            "true" => Val::Bool(true),
            "false" => Val::Bool(false),
            "null" | "nil" => Val::Nulo,
            "inf" => Val::Real(f64::INFINITY),
            "inf_neg" => Val::Real(f64::NEG_INFINITY),
            "nan" => Val::Real(f64::NAN),
            "NodePath" | "SubResource" | "ExtResource" => {
                self.espera('(')?;
                let s = match self.token()? {
                    Tk::Texto(s) => s,
                    Tk::Int(i) if id != "NodePath" => i.to_string(),
                    t => return self.erro(format!("esperava texto em {id}, veio {t:?}")),
                };
                self.espera(')')?;
                match id {
                    "NodePath" => Val::Caminho(s),
                    "SubResource" => Val::Sub(s),
                    _ => Val::Ext(s),
                }
            }
            "PackedStringArray" => {
                self.espera('(')?;
                let mut v = vec![];
                loop {
                    match self.token()? {
                        Tk::P(')') => break,
                        Tk::Texto(s) => v.push(s),
                        t => return self.erro(format!("esperava texto, veio {t:?}")),
                    }
                    match self.token()? {
                        Tk::P(',') => {}
                        Tk::P(')') => break,
                        t => return self.erro(format!("esperava ',' ou ')', veio {t:?}")),
                    }
                }
                Val::Textos(v)
            }
            "PackedByteArray" => {
                let volta = (self.i, self.linha);
                self.espera('(')?;
                match self.token()? {
                    Tk::Texto(s) => {
                        self.espera(')')?;
                        match base64_ler(&s) {
                            Some(b) => Val::Bytes(b),
                            None => return self.erro("base64 inválido"),
                        }
                    }
                    _ => {
                        (self.i, self.linha) = volta;
                        Val::Bytes(self.numeros()?.iter().map(|&n| n as u8).collect())
                    }
                }
            }
            "Array" => {
                self.espera('[')?;
                match self.token()? {
                    Tk::Id(t) if t == "ExtResource" || t == "SubResource" => {
                        self.nomeado(&t)?;
                    }
                    Tk::Id(_) => {}
                    t => return self.erro(format!("esperava o tipo da lista, veio {t:?}")),
                }
                for c in [']', '(', '['] {
                    self.espera(c)?;
                }
                let v = self.lista()?;
                self.espera(')')?;
                Val::Lista(v)
            }
            "Object" => {
                self.espera('(')?;
                let Tk::Id(classe) = self.token()? else { return self.erro("esperava a classe do objeto") };
                let mut props = vec![];
                loop {
                    match self.token()? {
                        Tk::P(')') => break,
                        Tk::P(',') => {
                            let k = self.token()?;
                            let k = self.valor(k)?;
                            self.espera(':')?;
                            let v = self.token()?;
                            props.push((k, self.valor(v)?));
                        }
                        t => return self.erro(format!("esperava ',' ou ')', veio {t:?}")),
                    }
                }
                Val::Objeto(classe, props)
            }
            _ => return self.erro(format!("a Godot não conhece o valor {id:?}")),
        })
    }

    fn numeros(&mut self) -> Res<Vec<f64>> {
        self.espera('(')?;
        let mut v = vec![];
        loop {
            match self.token()? {
                Tk::P(')') if v.is_empty() => return Ok(v),
                Tk::Int(i) => v.push(i as f64),
                Tk::Real(r) => v.push(r),
                Tk::Id(s) if s == "inf" => v.push(f64::INFINITY),
                Tk::Id(s) if s == "inf_neg" => v.push(f64::NEG_INFINITY),
                Tk::Id(s) if s == "nan" => v.push(f64::NAN),
                t => return self.erro(format!("esperava um número, veio {t:?}")),
            }
            match self.token()? {
                Tk::P(',') => {}
                Tk::P(')') => return Ok(v),
                t => return self.erro(format!("esperava ',' ou ')', veio {t:?}")),
            }
        }
    }

    fn lista(&mut self) -> Res<Vec<Val>> {
        let mut v = vec![];
        loop {
            match self.token()? {
                Tk::P(']') => return Ok(v),
                Tk::Fim => return self.erro("lista sem ]"),
                t => v.push(self.valor(t)?),
            }
            match self.token()? {
                Tk::P(',') => {}
                Tk::P(']') => return Ok(v),
                t => return self.erro(format!("esperava ',' ou ']', veio {t:?}")),
            }
        }
    }

    fn dic(&mut self) -> Res<Vec<(Val, Val)>> {
        let mut v = vec![];
        loop {
            let k = match self.token()? {
                Tk::P('}') => return Ok(v),
                Tk::Fim => return self.erro("dicionário sem }"),
                t => self.valor(t)?,
            };
            self.espera(':')?;
            let t = self.token()?;
            v.push((k, self.valor(t)?));
            match self.token()? {
                Tk::P(',') => {}
                Tk::P('}') => return Ok(v),
                t => return self.erro(format!("esperava ',' ou '}}', veio {t:?}")),
            }
        }
    }

    /// `[nome campo=valor ...]`; em project.godot (`simples`) é só `[nome]`.
    fn etiqueta(&mut self, simples: bool) -> Res<Bloco> {
        let linha = self.linha;
        self.i += 1;
        if simples {
            let ini = self.i;
            while self.i < self.t.len() && self.atual() != b']' {
                self.i += 1;
            }
            let nome = String::from_utf8_lossy(&self.t[ini..self.i]).trim().to_string();
            self.i += 1;
            return Ok(Bloco { nome, linha, ..Default::default() });
        }
        let Tk::Id(nome) = self.token()? else { return self.erro("esperava o nome da seção depois de '['") };
        let mut b = Bloco { nome, linha, ..Default::default() };
        loop {
            match self.token()? {
                Tk::P(']') => return Ok(b),
                Tk::Id(k) => {
                    self.espera('=')?;
                    let t = self.token()?;
                    let v = self.valor(t)?;
                    b.campos.push((k, v));
                }
                t => return self.erro(format!("esperava campo=valor em [{}], veio {t:?}", b.nome)),
            }
        }
    }
}

/// Lê o arquivo inteiro. O primeiro bloco de um .tscn/.tres é o cabeçalho; em project.godot
/// (`simples`) é o trecho antes da primeira seção.
pub fn ler(texto: &str, simples: bool) -> Res<Vec<Bloco>> {
    let mut l = Leitor { t: texto.as_bytes(), i: 0, linha: 1 };
    let mut blocos: Vec<Bloco> = if simples { vec![Bloco { linha: 1, ..Default::default() }] } else { vec![] };
    let mut nome = String::new();
    while l.i < l.t.len() {
        let c = l.atual();
        match c {
            b';' => {
                while l.i < l.t.len() && l.atual() != b'\n' {
                    l.i += 1;
                }
            }
            b'[' if nome.is_empty() => {
                let b = l.etiqueta(simples)?;
                blocos.push(b);
            }
            b'"' => nome = l.texto()?,
            b'=' => {
                l.i += 1;
                let linha = l.linha;
                let t = l.token()?;
                let v = l.valor(t)?;
                match blocos.last_mut() {
                    Some(b) => b.props.push((std::mem::take(&mut nome), v, linha)),
                    None => return l.erro("propriedade antes do cabeçalho"),
                }
            }
            _ => {
                if c == b'\n' {
                    l.linha += 1;
                } else if c > 32 {
                    // O nome pode ter acento: copia o caractere inteiro.
                    let n = if c < 0x80 { 1 } else { (c.leading_ones() as usize).clamp(1, 4) };
                    let fim = (l.i + n).min(l.t.len());
                    nome.push_str(&String::from_utf8_lossy(&l.t[l.i..fim]));
                    l.i = fim;
                    continue;
                }
                l.i += 1;
            }
        }
    }
    if !nome.is_empty() {
        return l.erro(format!("sobrou {nome:?} sem valor no fim do arquivo"));
    }
    Ok(blocos)
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(b: &[u8]) -> String {
    let mut o = String::with_capacity(b.len().div_ceil(3) * 4);
    for g in b.chunks(3) {
        let n = (g[0] as u32) << 16 | (g.get(1).copied().unwrap_or(0) as u32) << 8 | g.get(2).copied().unwrap_or(0) as u32;
        for k in 0..4 {
            o.push(if k <= g.len() { B64[(n >> (18 - 6 * k)) as usize & 63] as char } else { '=' });
        }
    }
    o
}

pub fn base64_ler(s: &str) -> Option<Vec<u8>> {
    let s: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    if s.len() % 4 != 0 {
        return None;
    }
    let mut o = Vec::with_capacity(s.len() / 4 * 3);
    for (q, g) in s.chunks(4).enumerate() {
        let vazios = g.iter().filter(|&&c| c == b'=').count();
        if vazios > 2 || (vazios > 0 && (q + 1) * 4 != s.len()) || g[..4 - vazios].contains(&b'=') {
            return None;
        }
        let mut n = 0u32;
        for &c in g {
            n = n << 6 | if c == b'=' { 0 } else { B64.iter().position(|&x| x == c)? as u32 };
        }
        o.extend(&n.to_be_bytes()[1..4 - vazios]);
    }
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_valores_e_secoes() {
        let t = "[gd_scene load_steps=2 format=3]\n\n[ext_resource type=\"Texture2D\" path=\"a.png\" id=\"1_a\"]\n\n[node name=\"Raiz\" type=\"Node2D\"]\nposition = Vector2(1.5, -2)\nmetadata/x = {\n\"a\": [1, 2.0, true, null],\n&\"b\": NodePath(\"../C\")\n}\n; comentário\n\"nome com espaço\" = PackedStringArray(\"x\", \"y\")\n0:0/0/physics_layer_0/polygon_0/points = PackedVector2Array(-8, -8, 8, -8, 8, 8)\ntexto = \"linha 1\nlinha \\\"2\\\" \\u00e9\"\n";
        let b = ler(t, false).unwrap();
        assert_eq!(b.len(), 3);
        assert_eq!(b[1].campo_texto("path"), Some("a.png"));
        let n = &b[2];
        assert_eq!(n.linha, 5);
        assert_eq!(n.prop("position").unwrap().nums("Vector2").unwrap(), [1.5, -2.0]);
        let d = n.prop("metadata/x").unwrap();
        assert_eq!(d.campo("a"), Some(&Val::Lista(vec![Val::Int(1), Val::Real(2.0), Val::Bool(true), Val::Nulo])));
        assert_eq!(d.campo("b"), Some(&Val::Caminho("../C".into())));
        assert_eq!(n.prop("nome com espaço"), Some(&Val::Textos(vec!["x".into(), "y".into()])));
        assert_eq!(n.prop("0:0/0/physics_layer_0/polygon_0/points").unwrap().nums("PackedVector2Array").unwrap().len(), 6);
        assert_eq!(n.prop("texto").unwrap().texto(), Some("linha 1\nlinha \"2\" é"));
    }

    #[test]
    fn recusa_o_que_a_engine_recusa() {
        for (t, pista) in [
            ("[gd_scene format=3]\na = Vector2(1)\n", "linha 2"),
            ("[gd_scene format=3]\n\na = Vetor(1, 2)\n", "linha 3"),
            ("[gd_scene format=3]\na = \"sem fim\n", "aspas"),
            ("[gd_scene format=3]\na = [1 2]\n", "','"),
            ("[gd_scene format=3]\na = PackedVector2Array(1, 2, 3)\n", "3 números"),
            ("a = 1\n", "cabeçalho"),
            ("[gd_scene format=3]\nsobrou\n", "sobrou"),
        ] {
            let e = ler(t, false).unwrap_err();
            assert!(e.contains(pista), "{e}");
        }
    }

    #[test]
    fn base64_vai_e_volta() {
        for n in 0..9u8 {
            let b: Vec<u8> = (0..n).map(|i| i.wrapping_mul(71)).collect();
            assert_eq!(base64_ler(&base64(&b)).unwrap(), b);
        }
        assert_eq!(base64(b"Ma"), "TWE=");
        assert!(base64_ler("abc").is_none() && base64_ler("a=bc").is_none());
    }
}
