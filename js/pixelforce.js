// Toca num <canvas> os personagens feitos pelo PixelForce. Sem biblioteca nenhuma.
//
//   import { carregar, preparar } from "./pixelforce.js";
//   const heroi = await carregar("arte/heroi/heroi", ["idle", "walk", "attack"]);
//   preparar(ctx, 3);                              // 3x, sem borrar
//   heroi.tocar("walk", "se");                     // ação e direção: s se e ne n no o so
//   heroi.ao = (nome, ponto) => { ... };           // "golpe", "projetil": hora do dano, com o lugar
//   a cada quadro:  heroi.andar(ms);  heroi.desenhar(ctx, x, y);   // x, y = onde ele pisa

export const DIRECOES = ["e", "se", "s", "so", "o", "no", "n", "ne"];

/** Direção do sprite para um movimento na tela (y para baixo). */
export function direcao(dx, dy, atual = "s") {
  return dx || dy ? DIRECOES[(Math.round(Math.atan2(dy, dx) / (Math.PI / 4)) + 8) % 8] : atual;
}

/** Amplia por um número inteiro e desliga a suavização: pixel art não pode borrar. */
export function preparar(ctx, escala = 1) {
  ctx.setTransform(escala, 0, 0, escala, 0, 0);
  ctx.imageSmoothingEnabled = false;
}

/** base: caminho sem a ação ("arte/heroi/heroi" lê heroi_idle.json e heroi_idle.png). */
export async function carregar(base, acoes) {
  const folhas = {};
  await Promise.all(acoes.map(async (acao) => {
    const url = `${base}_${acao}`;
    const r = await fetch(`${url}.json`);
    if (!r.ok) throw new Error(`${url}.json: ${r.status}`);
    const imagem = new Image();
    imagem.src = `${url}.png`;
    const [dados] = await Promise.all([r.json(), imagem.decode()]);
    folhas[acao] = { dados, imagem };
  }));
  return new Boneco(folhas);
}

export class Boneco {
  constructor(folhas) {
    this.folhas = folhas;
    this.ao = null;
    this.tocar(Object.keys(folhas)[0], "s");
  }

  /** Troca a ação ou a direção. Só a direção mudou: continua do mesmo quadro. */
  tocar(acao, dir = this.dir, { recomeca = false } = {}) {
    const folha = this.folhas[acao];
    if (!folha) throw new Error(`ação não carregada: ${acao}`);
    const nome = `${acao}_${dir}`;
    const faixa = folha.dados.meta.frameTags.find((t) => t.name === nome);
    if (!faixa) throw new Error(`não há ${nome}`);
    if (acao !== this.acao || recomeca) Object.assign(this, { k: 0, t: 0, fim: false, novo: true });
    Object.assign(this, { acao, dir, folha, faixa, info: folha.dados.pixelforce.tags[nome] });
    this.k = Math.min(this.k, faixa.to - faixa.from);
    return this;
  }

  /** Passa o tempo, em milissegundos. Ação sem repetição para no último quadro, com `fim` ligado. */
  andar(ms) {
    if (this.novo) { this.novo = false; this.#avisar(); }
    this.t += ms;
    while (!this.fim) {
      const dura = this.folha.dados.frames[this.faixa.from + this.k].duration;
      if (this.t < dura) return;
      this.t -= dura;
      if (this.faixa.from + this.k < this.faixa.to) this.k++;
      else if (this.info.loop) this.k = 0;
      else { this.fim = true; return; }
      const acao = this.acao;
      this.#avisar();
      if (this.acao !== acao) return; // o aviso trocou a ação
    }
  }

  #avisar() {
    const p = this.info.pivot;
    for (const e of this.info.eventos ?? [])
      if (e.quadro === this.k) this.ao?.(e.nome, { x: (e.x ?? p.x) - p.x, y: (e.y ?? p.y) - p.y });
  }

  /** x, y: o ponto do chão em que ele pisa. */
  desenhar(ctx, x, y) {
    const { x: sx, y: sy, w, h } = this.folha.dados.frames[this.faixa.from + this.k].frame;
    const p = this.info.pivot;
    ctx.drawImage(this.folha.imagem, sx, sy, w, h, Math.round(x - p.x), Math.round(y - p.y), w, h);
  }
}
