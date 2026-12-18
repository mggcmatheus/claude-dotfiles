"""Gera um HTML autocontido a partir de uma nota markdown do vault.

Uso: python3 -I gerar_html.py <origem.md> <destino.html>

Blocos ```fluxo viram um diagrama SVG (sintaxe no SKILL.md).
"""
import html as h
import re
import sys

import markdown

CSS = """
:root{--bg:#f7f7f5;--card:#fff;--fg:#1d1f23;--muted:#5d6370;--line:#e3e4e8;--accent:#2f6f4e;--code:#f0f1f3}
@media (prefers-color-scheme:dark){:root{--bg:#15171a;--card:#1d2024;--fg:#e6e7ea;--muted:#9aa0ab;--line:#2e3238;--accent:#6fbf8f;--code:#262a30}}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.65 system-ui,-apple-system,"Segoe UI",Roboto,sans-serif}
.layout{display:grid;grid-template-columns:240px minmax(0,1fr);gap:40px;max-width:1280px;margin:0 auto;padding:40px 16px}
nav{position:sticky;top:24px;align-self:start;font-size:14px;max-height:calc(100vh - 48px);overflow-y:auto}
nav .titulo{font-weight:600;color:var(--muted);text-transform:uppercase;letter-spacing:.06em;font-size:12px;margin-bottom:8px}
nav ul{list-style:none;margin:0;padding:0}
nav a{display:block;padding:5px 10px;border-left:2px solid var(--line);color:var(--muted);text-decoration:none}
nav a:hover{color:var(--accent);border-color:var(--accent)}
main{background:var(--card);border:1px solid var(--line);border-radius:12px;padding:40px 48px;min-width:0}
h1{font-size:2rem;margin:0 0 12px;line-height:1.2}
h2{font-size:1.4rem;margin:48px 0 12px;padding-top:16px;border-top:1px solid var(--line);color:var(--accent)}
h3{font-size:1.1rem;margin:28px 0 8px}
a{color:var(--accent)}
code{background:var(--code);padding:1px 6px;border-radius:4px;font-size:.88em}
pre{background:var(--code);padding:16px;border-radius:8px;overflow-x:auto;line-height:1.45}
pre code{padding:0;background:none}
blockquote{margin:16px 0;padding:4px 16px;border-left:3px solid var(--accent);color:var(--muted)}
.tabela{overflow-x:auto;margin:16px 0}
table{border-collapse:collapse;width:100%;font-size:14px}
th,td{border-bottom:1px solid var(--line);padding:8px 10px;text-align:left;vertical-align:top}
th{background:var(--code);font-weight:600}
li{margin:4px 0}
.fluxo{margin:24px 0;overflow-x:auto}
.fluxo svg{width:100%;height:auto;display:block}
.fluxo .cx{fill:var(--code);stroke:var(--line);stroke-width:1.5}
.fluxo .cx.dest{stroke:var(--accent);stroke-width:2}
.fluxo .faixa{fill:none;stroke:var(--line);stroke-dasharray:5 4}
.fluxo text{text-anchor:middle;fill:var(--fg);font-family:inherit}
.fluxo .tit{font-size:17px;font-weight:600}
.fluxo .sub{font-size:13px;fill:var(--muted)}
.fluxo .rot{font-size:12px;fill:var(--accent);font-weight:600}
.fluxo .ln{stroke:var(--accent);stroke-width:2}
.fluxo .pt{fill:var(--accent)}
@media (max-width:860px){.layout{grid-template-columns:1fr}nav{position:static;max-height:none}main{padding:24px 16px}}
@media print{nav{display:none}.layout{display:block}main{border:none}}
"""

LARGURA, PASSO = 180, 253  # caixa e distância entre caixas, em unidades do viewBox


def fluxo_svg(fonte):
    caixas, setas, faixas = [], {}, []
    for linha in fonte.strip().splitlines():
        linha = linha.strip()
        if not linha:
            continue
        if linha.startswith(">"):
            setas[len(caixas) - 1] = linha[1:].strip()
        elif linha.startswith("="):
            intervalo, _, texto = linha[1:].partition("|")
            i, _, j = intervalo.strip().partition("-")
            faixas.append((int(i) - 1, int(j or i) - 1, texto.strip()))
        else:
            destaque = linha.startswith("*")
            titulo, *subs = [p.strip() for p in linha.lstrip("*").split("|")]
            caixas.append((titulo, subs[:3], destaque))

    xs = [10 + i * PASSO for i in range(len(caixas))]
    partes = []
    for x, (titulo, subs, destaque) in zip(xs, caixas):
        cls = "cx dest" if destaque else "cx"
        partes.append(f'<rect x="{x}" y="40" width="{LARGURA}" height="120" rx="12" class="{cls}"/>'
                      f'<text x="{x + 90}" y="74" class="tit">{h.escape(titulo)}</text>')
        partes += [f'<text x="{x + 90}" y="{102 + k * 20}" class="sub">{h.escape(s)}</text>'
                   for k, s in enumerate(subs)]
    for i, rotulo in setas.items():
        if 0 <= i < len(xs) - 1:
            x = xs[i]
            partes.append(f'<line x1="{x + 184}" y1="100" x2="{x + 255}" y2="100" class="ln" '
                          f'marker-end="url(#ponta)"/><text x="{x + 218}" y="90" class="rot">{h.escape(rotulo)}</text>')
    for i, j, texto in faixas:
        x0, x1 = xs[i], xs[j] + LARGURA
        partes.append(f'<rect x="{x0}" y="190" width="{x1 - x0}" height="40" rx="8" class="faixa"/>'
                      f'<text x="{(x0 + x1) / 2}" y="215" class="sub">{h.escape(texto)}</text>')

    largura = xs[-1] + LARGURA + 11 if xs else 200
    altura = 250 if faixas else 190
    rotulo = h.escape(" → ".join(c[0] for c in caixas))
    return (f'<figure class="fluxo"><svg viewBox="0 0 {largura} {altura}" '
            f'style="min-width:{min(largura, 620) * 0.65:.0f}px" role="img" aria-label="Fluxo: {rotulo}">'
            '<defs><marker id="ponta" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" '
            'orient="auto"><path d="M0,0L10,5L0,10z" class="pt"/></marker></defs>'
            + "".join(partes) + "</svg></figure>")


def main():
    origem, destino = sys.argv[1], sys.argv[2]
    texto = open(origem, encoding="utf-8").read()
    # Frontmatter do Obsidian não aparece no documento.
    texto = re.sub(r"\A---\n.*?\n---\n", "", texto, flags=re.S)

    # Os SVGs entram por marcador para o markdown não escapar o conteúdo.
    figuras = []

    def guardar(m):
        figuras.append(fluxo_svg(m.group(1)))
        return f"\n\nFLUXO{len(figuras) - 1}FIM\n\n"

    texto = re.sub(r"^```fluxo\n(.*?)^```", guardar, texto, flags=re.S | re.M)

    md = markdown.Markdown(extensions=["tables", "fenced_code", "toc", "sane_lists"],
                           extension_configs={"toc": {"toc_depth": "2-2"}})
    corpo = md.convert(texto)
    for i, svg in enumerate(figuras):
        corpo = corpo.replace(f"<p>FLUXO{i}FIM</p>", svg)
    corpo = corpo.replace("<table>", '<div class="tabela"><table>').replace("</table>", "</table></div>")

    titulos = [t for t in md.toc_tokens if t["level"] == 1]
    titulo = titulos[0]["name"] if titulos else origem.rsplit("/", 1)[-1].removesuffix(".md")
    secoes = [t for h1 in titulos for t in h1.get("children", [])] or \
             [t for t in md.toc_tokens if t["level"] == 2]
    itens = "".join(f'<li><a href="#{t["id"]}">{t["name"]}</a></li>' for t in secoes)

    pagina = f"""<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{titulo}</title><style>{CSS}</style></head>
<body><div class="layout"><nav><div class="titulo">Seções</div><ul>{itens}</ul></nav>
<main>{corpo}</main></div></body></html>
"""
    open(destino, "w", encoding="utf-8").write(pagina)
    print(f"ok: {destino} ({len(figuras)} fluxo(s), {corpo.count('<table>')} tabela(s))")


if __name__ == "__main__":
    main()
