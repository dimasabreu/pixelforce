//! 32 ícones 16x16. Cada um é um mapa de até 14x14 só com o preenchimento: letra = material
//! e tom. O contorno escuro de 1 px é gerado por código, igual em todos.
use crate::pecas::carimbo;
use crate::tema::cores_hex;
use pf_core::{Palette, Res, Sprite, N4};

/// Materiais: (rampa, letras do tom escuro ao claro, cores).
const MATERIAIS: &[(&str, &str, &str)] = &[
    ("icone_aco", "1234", "3d4260 6c7a9c aebcd2 f2f7fb"),
    ("icone_ouro", "abcde", "794633 b97a35 ecaa44 f6d965 fbf6e4"),
    ("icone_madeira", "mnopq", "29151e 4f2c27 794633 a9683f d79a60"),
    ("icone_vermelho", "rstu", "6b1a34 a3263c e0484a ffa088"),
    ("icone_azul", "fghi", "23307a 2f62c0 5fa8ee c4ecff"),
    ("icone_verde", "FGHI", "17453a 2f8a4a 74c850 dcf596"),
    ("icone_roxo", "RSTU", "2f1a55 5a2f96 8d55cf cfa2f5"),
    ("icone_osso", "wxyz", "735e6e b59c8c e4d6b8 fbf6e4"),
    ("icone_fogo", "LMNO", "ca5349 e4813a f6c945 fff4c4"),
];
const CONTORNO: &str = "0f0c16";

const DESENHOS: &[(&str, &str)] = &[
    ("espada", "...........443\n..........4432\n.........44321\n........44321\n.......44321\n......44321\n.....44321\n.d..44321\n.cd44321\n..cd321\n..ocdb\n.on.cdb\non...cb\nd............."),
    ("espadao", "..........4443\n.........44332\n........443321\n.......4433221\n......4433221\n.....4433221\n....4433221\nd..4433221\ncd4433221\n.cdd3221\n..ctd21\n.onbddc\nono..bcc\ncd.....b"),
    ("adaga", "..............\n..........44\n.........4432\n........44321\n.......44321\n......44321\n..d..44321\n..cd44321\n...cd321\n...Tcdb\n..TS.cdb\n.TS...cb\nbc\n.b"),
    ("arco", "...cc\n...zpq\n...z.op\n...z..op\n...z...op\n...z....oq\n...z....bdc\n...z....bdc\n...z....oq\n...z...on\n...z..on\n...z.on\n...zon\n...cc"),
    ("flecha", "..........4443\n.........34432\n..........4321\n.........p321\n........po.1\n.......po\n......po\n.....po\n....po\n.u.po\ntsuo\nstst\n.sts\n..st"),
    ("cajado", ".........iii\n........ihhhg\n.......cihhgg\n.......cchggg\n......p.ccggb\n.......pocbb\n......pon\n.....pon\n....pon\n...pon\n..pon\n.pon\npon\non"),
    ("escudo", ".dddddddddddc\n.dihhhdcgggfb\n.dhhhhdcgggfb\n.dhhhhdcgggfb\n.dddddedccccb\n.dccccdcbbbbb\n.dhhhhdcgggfb\n.dhhhhdcgggfb\n.chhhgdcggffb\n..chhgdcgffb\n...chgdcgfb\n....cgdcfb\n.....cdcb\n......cb"),
    ("elmo", "......tt\n.....tust\n....344322\n...34443221\n..3444332211\n..3443332211\n..ddddccccbb\n..3kkkk3kkkk\n..34kkk3kkk1\n..344kk2kk21\n..3343k2k221\n..3343k2k221\n...343k2k21\n....33k2k1"),
    ("bota", "....opppqo\n....nopppo\n....bccccb\n....noopp\n....noopp\n....noopp\n....nooopp\n...nooooppqp\n..nooooopppqp\n..noooooopppqp\n..nnooooooooon\n..mmnnnnnnnnnm\n..mm..mmmmmmmm"),
    ("anel", ".....hii\n....ghiih\n....gghhg\n.....ggg\n....ddcdd\n...dc...cc\n..dc.....cb\n..dc.....cb\n..dc.....cb\n..cc.....cb\n...cb...cb\n....cbbbb\n.....bbb"),
    ("pocao_vida", ".....oppo\n.....noon\n.....4332\n.....4232\n....4uu332\n...4uuttss2\n..4uuttttss2\n..3utttttss1\n..3uttttsss1\n..3tttttssr1\n...2ttsssr1\n....2ssrr1\n.....1111"),
    ("pocao_mana", "....oppppo\n.....noon\n.....4332\n.....4232\n.....4332\n.....3h32\n....3hhg1\n....3ihg1\n...3ihhgg1\n...3ihhggf1\n..3ihhhgggf1\n..3hhhggggf1\n..1ggggfff11\n...11111111"),
    ("pergaminho", "..yzzzzzzzzzy\n.yxzzzzzzzzyxy\n.wxyzzzzzzzyww\n..yzzzzzzzzy\n..yzoooooozy\n..yzzzzzzzzx\n..yzooooozzx\n..yzzzzzzzzx\n..yzoooztszx\n..yzzzzssrzx\n.xyyyyyyyyyyx\nxzyxxxxxxxxxyx\n.wxyyyyyyyyxw"),
    ("livro", "..TTTTTTTTTT\n.TUUTTTTTTTSS\n.TUcTTTTTTcSR\n.TTTTTddTTTSR\n.TTTTdcccTTSR\n.TTTTdcbcTTSR\n.TTTTTccTTTSR\n.TTTTTTTTTTSR\n.TTcTTTTTTcSR\n.SSSSSSSSSSSR\n.Szzzzzzzzyy\n.Syyyyyyyyyx\n..RRRRRRRRRR"),
    ("chave", ".ddddd\nddc.cdc\ndc...cc\ndc...cb\ndcc.ccb\n.cccbbdc\n..bbb.cdc\n.......cdc\n........cdc.cb\n.........cdcb\n.........ccdc\n..........b.dc\n.........cb..c"),
    ("moeda", "....eddddd\n..eddcccccdc\n.edcccccccccb\n.dcccbddbcccb\nedccbdccdbcccb\ndcccdcccccbccb\ndcccdccbbbbccb\ndcccdcccccbccb\ndcccbdccdbcccb\n.dcccbddbcccb\n.dcccccccccbb\n..ccccccccbb\n....bbbbbb"),
    ("gema", "..............\n..IIIIIIHHHH\n.IIHHHHHHGGGG\nIIHIHHHHGHGGGF\nHIIHHHHHHGGGFF\nGGGGGGGGGFFFFF\n.HIHHHHHGGGFF\n..HIHHHHGGFF\n...HIHHGGFF\n....HHHGFF\n.....HGFF\n......GF"),
    ("bomba", "..........NM\n.........OONM\n.......qpNOM\n......q..ML\n.....33p\n....2222\n...1222211\n..123322111\n.12343221111\n.12332221111\n.12222221111\n.11222211111\n..111111111\n...1111111"),
    ("carne", "......sttts\n....sttuutts\n...sttuuuttss\n...stuuttttss\n...sttuttttsss\n...sttttttsssr\n...sttttttsssr\n....ttttsssrr\n.zz.ysssssrr\nzyyyyxsrrrr\nzyyyx\n.zxyz\n..zz"),
    ("maca", ".......n.HH\n......nn.HGG\n......n.GG\n..tttt.nttss\n.tuuttttttss\n.tuutttttttss\nttuttttttttss\nttttttttttssr\nttttttttttssr\n.tttttttttssr\n.sttttttttsr\n..sttttsssrr\n...ssss.srr"),
    ("pena", "...........ii\n.........iihi\n.......iihhih\n......ihhihhg\n.....ihhihhg\n....ihhihhgg\n....ihihhhg\n...zhihhgg\n...zihhhg\n...zihgg\n...zyy\n..y\n.x\nx"),
    ("osso", ".........zz\n........zyzz\n........zyyzzz\n.........zyyyz\n........zyyxx\n.......zyyx\n......zyyx\n.....zyyx\n....zyyx\n.zz.yyx\nzyyzyyx\nxyyyyyx\n..xzyyx\n...xxx"),
    ("caveira", "....zzzzzz\n..zzzzzzzzyy\n.zzzzzzzzyyyx\n.zzzzzzzzyyyx\n.zzzzzzzyyyyx\n.zkkkzzykkkyx\n.zkkkkykkkkyx\n.zkkkzzykkkyx\n.yzzzkkzyyyx\n..yyykkyyyxx\n...yzyzyyx\n...ykykykx\n...yyyyyxx\n....xxxxx"),
    ("coracao", "..............\n..ttt...ttt\n.tuuut.tttts\ntuuuttttttttss\ntuuttttttttsss\ntutttttttttsss\nttttttttttsssr\n.ttttttttsssr\n..tttttttssr\n...tttttssr\n....tttssr\n.....tssr\n......sr"),
    ("estrela", "......de\n......dd\n.....eddc\n.....eddc\neeeeeddccccccc\n.ddddddccccbb\n..ddddddccbb\n...dddddccb\n...ddddcccb\n..dddddcccbb\n..dddc..ccbb\n.ddcc....cbbb\n.dc........bb"),
    ("raio", ".......eeee\n......eddd\n.....eddd\n....eddd\n...eddddddd\n..eddddddc\n......ddc\n.....ddc\n....ddc\n...ddc\n...dc\n..dc\n..c"),
    ("fogo", "......M\n......MM\n.....LMM..L\n..L..MMMM.M\n..M.LMNMMMM\n..MMMNNNMMML\n.LMMNNNNNMMM\n.MMNNOONNNMM\n.MMNOOOONNMM\n.MNNOOOOONMM\n.LMNOOOOONML\n..MNNOOONMM\n..LMMNNNMML\n....LMMML"),
    ("gelo", "......i\n.....iih\n.....ihh\n.....ihhg\n..i..ihhg\n.iih.ihhg..h\n.ihg.ihhg.ihg\n.ihgfihhgfihg\n.ihhgihhgihhg\n..ihgihhgihg\n..ihhihhghgg\n...ihhhhhgg\n....gggggf"),
    ("veneno", "......H\n.....HH\n.....IHG\n....IHHG\n....IHHGG\n...IHHHGGG\n..IHHHHHGGG\n..IHkkHkkGG\n.IHHkkHkkGGF\n.IHHHHkHGGGF\n.HHHHHHGGGFF\n..HHkHkHkGF\n..GGHHGGGFF\n....GFFFF"),
    ("cura", "....HHHHH\n....IIIIG\n....IHHHG\n....IHHHG\nHHHHIHHHGHHHHG\nIIIIHHHHHIIIHG\nIHHHHHHHHHHHHG\nIHHHHHHHHHHHGG\nGGGGGHHHGGGGGF\n....IHHHG\n....IHHHG\n....IHHGG\n....GGGGF"),
    ("engrenagem", ".....4332\n..3..3332..2\n.34333333222\n..34332223221\n..333....322\n4333......3222\n333........222\n333........221\n3332......2221\n..332....222\n.332222222221\n..2..3221..1\n.....2211"),
    ("mapa", "..............\nzzzz.xyyy.zzzz\nzzzzyxyyyyzzzz\nzHzzyxyggyzzzz\nzHHzyxygggzzzz\nzHzzyxyyggztzt\nzzzzyxyyyyzztz\nzozzyxyyyyztzt\nzzozyxoyoozzzz\nzzzzoxyyyyzzzz\nzzzzyxyyyyzzzz\nzzzzyxyyyyzzzz\n.zzz.xyyy..zzz"),
];

/// Nomes dos ícones, na ordem do atlas.
pub fn icones() -> Vec<&'static str> {
    DESENHOS.iter().map(|d| d.0).collect()
}

/// Desenha um ícone 16x16, acrescentando à paleta só as cores que faltarem (com rampas
/// `icone_*`, para poder escurecer por `shift`).
pub fn icone(nome: &str, pal: &mut Palette) -> Res<Sprite> {
    let d = DESENHOS.iter().find(|d| d.0 == nome).ok_or_else(|| format!("icone '{nome}' nao existe; use {}", icones().join(", ")))?.1;
    let k = cores_hex(CONTORNO).first().map_or(1, |&c| pal.ensure(c, 0.02));
    let mut mapa: Vec<(char, u8)> = vec![('k', k)];
    for (rampa, letras, cores) in MATERIAIS {
        if !d.contains(|c| letras.contains(c)) {
            continue;
        }
        let cores = cores_hex(cores);
        mapa.extend(letras.chars().zip(&cores).map(|(l, &c)| (l, pal.ensure(c, 0.02))));
        if pal.ramp(rampa).is_none() {
            let mut com_contorno = cores_hex(CONTORNO);
            com_contorno.extend(cores);
            pal.add_ramp(rampa, &com_contorno, 0.02);
        }
    }
    let mut s = Sprite::new(16, 16);
    carimbo(&mut s, 1, 1, d, |ch| mapa.iter().find(|m| m.0 == ch).map_or(0, |m| m.1));
    let base = s.clone();
    for y in 0..16 {
        for x in 0..16 {
            if !base.opaque(x, y) && N4.iter().any(|&(a, b)| base.opaque(x + a, y + b)) {
                s.set(x, y, k);
            }
        }
    }
    Ok(s)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mapas_cabem_em_14x14_e_so_usam_letras_conhecidas() {
        for (n, d) in DESENHOS {
            assert!(d.lines().count() <= 14, "{n}: linhas demais");
            for l in d.lines() {
                assert!(l.len() <= 14, "{n}: linha larga demais: {l}");
                for ch in l.chars() {
                    assert!(ch == '.' || ch == 'k' || MATERIAIS.iter().any(|m| m.1.contains(ch)), "{n}: letra {ch}");
                }
            }
        }
    }
}
