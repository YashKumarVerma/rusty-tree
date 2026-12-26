# /// script
# requires-python = ">=3.11"
# dependencies = ["markdown-it-py==3.0.0", "pygments==2.19.2"]
# ///
"""Turn README.md and lessons/*.md into the static site in docs/.

Run from anywhere:  uv run site/build.py
"""

import hashlib
import html
import re
import shutil
from pathlib import Path

from markdown_it import MarkdownIt
from pygments import highlight
from pygments.formatters import HtmlFormatter
from pygments.lexers import get_lexer_by_name

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
OUT = ROOT / "docs"
REPO = "https://github.com/YashKumarVerma/rusty-tree"
ASSETS = ("style.css", "site.js")
LABELS = {"rust": "Rust", "go": "Go", "c": "C", "sh": "Shell", "python": "Python"}


def slugify(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def fence(self, tokens, idx, options, env):
    info = tokens[idx].info.strip()
    lang, _, flags = info.partition(",")
    code = tokens[idx].content
    if lang in LABELS:
        body = highlight(code, get_lexer_by_name(lang), HtmlFormatter(nowrap=True))
    else:
        body = html.escape(code)
    fails = "compile_fail" in flags
    label = LABELS.get(lang, "Output")
    if fails:
        label += ": does not compile"
    cls = "code fails" if fails else "code"
    return (
        f'<figure class="{cls}"><figcaption>{label}</figcaption>'
        f'<pre tabindex="0"><code>{body}</code></pre></figure>\n'
    )


def make_parser() -> MarkdownIt:
    md = MarkdownIt("commonmark", {"html": True}).enable("table")
    md.add_render_rule("fence", fence)
    md.add_render_rule("table_open", lambda *a: '<div class="table"><table>\n')
    md.add_render_rule("table_close", lambda *a: "</table></div>\n")
    return md


def render(md: MarkdownIt, text: str) -> str:
    tokens = md.parse(text)
    seen: dict[str, int] = {}
    for i, tok in enumerate(tokens):
        if tok.type == "heading_open" and tok.tag != "h1":
            slug = slugify(tokens[i + 1].content)
            n = seen.get(slug, 0)
            seen[slug] = n + 1
            tok.attrSet("id", f"{slug}-{n}" if n else slug)
    body = md.renderer.render(tokens, md.options, {})
    # Links between markdown files become links between pages.
    return re.sub(r'href="(?:lessons/)?(\d\d-[\w-]+)\.md"', r'href="\1.html"', body)


def nav(pages, current: str) -> str:
    def link(slug, label):
        here = ' aria-current="page"' if slug == current else ""
        return f'<a href="{slug}.html"{here} data-page="{slug}">{label}</a>'

    items = "".join(
        f'<li>{link(slug, f"<b>{num}</b> {html.escape(title)}")}</li>' for slug, num, title, _ in pages
    )
    return f'{link("index", "rusty-tree")}<ul>{items}</ul>'


def pager(pages, i: int) -> str:
    before = pages[i - 1] if i > 0 else ("index", "", "Overview", "")
    parts = [f'<a rel="prev" href="{before[0]}.html"><small>Previous</small>{html.escape(before[2])}</a>']
    if i + 1 < len(pages):
        after = pages[i + 1]
        parts.append(f'<a rel="next" href="{after[0]}.html"><small>Next</small>{html.escape(after[2])}</a>')
    return f'<nav class="pager" aria-label="Previous and next lesson">{"".join(parts)}</nav>'


def main() -> None:
    md = make_parser()
    template = (SITE / "template.html").read_text(encoding="utf-8")
    # A content hash in the URL stops browsers and CDNs serving stale assets.
    for asset in ASSETS:
        digest = hashlib.sha256((SITE / asset).read_bytes()).hexdigest()[:10]
        template = template.replace(f'"{asset}"', f'"{asset}?v={digest}"')

    pages = []
    for path in sorted((ROOT / "lessons").glob("*.md")):
        text = path.read_text(encoding="utf-8")
        num, title = re.match(r"# (\d\d)\. (.+)", text).groups()
        pages.append((path.stem, num, title, text))

    OUT.mkdir(exist_ok=True)
    for old in OUT.glob("*.html"):
        old.unlink()

    def write(slug, title, description, body, extra=""):
        page = template
        for key, value in {
            "title": html.escape(title),
            "description": html.escape(description, quote=True),
            "nav": nav(pages, slug),
            "slug": slug,
            "repo": REPO,
            "extra": extra,
            "body": body,
        }.items():
            page = page.replace("{{" + key + "}}", value)
        (OUT / f"{slug}.html").write_text(page, encoding="utf-8")

    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    write("index", "rusty-tree: learn Rust by rebuilding tree",
          "Twelve lessons that rebuild the tree command in Rust, for people who know Go or Python.",
          render(md, readme))

    for i, (slug, num, title, text) in enumerate(pages):
        done = f'<label class="done"><input type="checkbox" data-done="{slug}"> Lesson {num} done, tests pass</label>'
        write(slug, f"{num}. {title} | rusty-tree",
              f"Lesson {num} of rusty-tree: {title}.",
              render(md, text), done + pager(pages, i))

    for asset in ASSETS:
        shutil.copy(SITE / asset, OUT / asset)
    (OUT / ".nojekyll").touch()  # serve the files as they are
    print(f"wrote {len(pages) + 1} pages to {OUT.relative_to(ROOT)}/")


if __name__ == "__main__":
    main()
