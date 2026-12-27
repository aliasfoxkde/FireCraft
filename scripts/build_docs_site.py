#!/usr/bin/env python3
"""Build the static FireCraft documentation portal under site/documentation/.

Generates:
  - site/documentation/catalog.json
  - site/documentation/content/*.html

Zero third-party dependencies so it runs identically on Windows, Linux, and CI.
"""

from __future__ import annotations

import html
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "site" / "documentation"
CONTENT_DIR = OUT_DIR / "content"

# Curated catalog order: (source_rel_path, section, route, optional_figure)
# optional_figure = (screenshot_filename, caption) injected after intro when the
# source markdown does not already embed an image.
CURATED_DOCS: list[tuple[str, str, str, tuple[str, str] | None]] = [
    # Tutorials
    ("docs/tutorials/README.md", "Tutorials", "tutorials/index.html", None),
    (
        "docs/tutorials/getting-started.md",
        "Tutorials",
        "tutorials/getting-started.html",
        ("01-workspace-home.png", "FireCraft default workspace: tool rail, infinite canvas, right dock (Optimize, Layers, Palette), and bottom Properties inspector."),
    ),
    (
        "docs/tutorials/drawing-and-editing.md",
        "Tutorials",
        "tutorials/drawing-and-editing.html",
        ("05-tool-pen.png", "Vector editing with the Pen tool, anchor points, and live Properties inspector."),
    ),
    (
        "docs/tutorials/pages-and-states.md",
        "Tutorials",
        "tutorials/pages-and-states.html",
        ("06-tool-text.png", "Multi-page layout and typography inside the FireCraft workspace."),
    ),
    (
        "docs/tutorials/optimize-and-export.md",
        "Tutorials",
        "tutorials/optimize-and-export.html",
        ("08-tool-slice.png", "Web slicing and the Optimize export panel for PNG, JPEG, GIF, and WebP."),
    ),
    (
        "docs/tutorials/keybindings.md",
        "Tutorials",
        "tutorials/keybindings.html",
        ("10-command-palette.png", "Command Palette (Ctrl+K) for instant access to panels, tools, and workspace presets."),
    ),
    (
        "docs/tutorials/vector-precision-and-paths.md",
        "Tutorials",
        "tutorials/vector-precision-and-paths.html",
        None,
    ),
    (
        "docs/tutorials/bitmap-editing-and-filters.md",
        "Tutorials",
        "tutorials/bitmap-editing-and-filters.html",
        None,
    ),
    (
        "docs/tutorials/animation-and-states.md",
        "Tutorials",
        "tutorials/animation-and-states.html",
        None,
    ),
    (
        "docs/tutorials/cli-mcp-automation.md",
        "Tutorials",
        "tutorials/cli-mcp-automation.html",
        None,
    ),
    (
        "docs/tutorials/extension-marketplace-and-opt-in-tools.md",
        "Tutorials",
        "tutorials/extension-marketplace-and-opt-in-tools.html",
        None,
    ),
    # Feature guides
    ("docs/features/README.md", "Feature guides", "features/index.html", None),
    (
        "docs/features/TOOLS-REFERENCE.md",
        "Feature guides",
        "features/tools-reference.html",
        ("02-tool-select.png", "The 3-column CS6-style Tools rail grouped into Select, Bitmap, Vector, Web, Colors, and View."),
    ),
    (
        "docs/features/PANELS-AND-EFFECTS.md",
        "Feature guides",
        "features/panels-and-effects.html",
        ("07-tool-brush.png", "Brush painting and docked panel groups including Optimize, Layers, and Palette."),
    ),
    (
        "docs/features/textures-and-styles.md",
        "Feature guides",
        "features/textures-and-styles.html",
        None,
    ),
    (
        "docs/features/animation-studio.md",
        "Feature guides",
        "features/animation-studio.html",
        None,
    ),
    (
        "docs/features/extensions-and-marketplace.md",
        "Feature guides",
        "features/extensions-and-marketplace.html",
        None,
    ),
    (
        "docs/features/desktop-portable-and-web.md",
        "Feature guides",
        "features/desktop-portable-and-web.html",
        None,
    ),
    (
        "docs/features/vector-paths.md",
        "Feature guides",
        "features/vector-paths.html",
        ("03-tool-subselect.png", "Subselection tool (A) displaying vector anchors and cubic Bézier control handles."),
    ),
    (
        "docs/features/gradients.md",
        "Feature guides",
        "features/gradients.html",
        ("09-tool-gradient.png", "Interactive gradient fill controls inside the FireCraft workspace."),
    ),
    (
        "docs/features/find-replace.md",
        "Feature guides",
        "features/find-replace.html",
        ("11-find-replace-modal.png", "Find & Replace modal (Ctrl+F) supporting text, name, font, and color extraction swatches."),
    ),
    (
        "docs/features/infinite-canvas.md",
        "Feature guides",
        "features/infinite-canvas.html",
        None,
    ),
    (
        "docs/features/file-browser.md",
        "Feature guides",
        "features/file-browser.html",
        None,
    ),
    (
        "docs/features/native-fireworks-interop.md",
        "Feature guides",
        "features/native-fireworks-interop.html",
        None,
    ),
    (
        "docs/features/API-MCP-SDK-REFERENCE.md",
        "Feature guides",
        "features/api-mcp-sdk.html",
        None,
    ),
    # Extensions
    ("docs/extensions/README.md", "Extensions", "extensions/index.html", None),
    ("docs/extensions/intuitive-3d-viewer.md", "Extensions", "extensions/intuitive-3d-viewer.html", None),
    ("docs/extensions/godot-integration.md", "Extensions", "extensions/godot-integration.html", None),
    ("docs/extensions/sprite-character-sheet-creator.md", "Extensions", "extensions/sprite-character-sheet-creator.html", None),
    ("docs/extensions/storyboard-creator.md", "Extensions", "extensions/storyboard-creator.html", None),
    ("docs/extensions/manga-comic-creator.md", "Extensions", "extensions/manga-comic-creator.html", None),
    ("docs/extensions/sculta-integration.md", "Extensions", "extensions/sculta-integration.html", None),
    ("docs/extensions/file-manager-media-organizer.md", "Extensions", "extensions/file-manager-media-organizer.html", None),
    # Product
    ("README.md", "Product", "product/readme.html", None),
    ("docs/USAGE.md", "Product", "product/usage.html", None),
    ("docs/FEATURES.md", "Product", "product/features.html", None),
    ("docs/CS6-PARITY.md", "Product", "product/cs6-parity.html", None),
    # Reference
    ("docs/SHORTCUTS.md", "Reference", "reference/shortcuts.html", None),
    ("docs/APP-CANVAS-SHORTCUTS.md", "Reference", "reference/canvas-shortcuts.html", None),
    ("docs/GLOSSARY.md", "Reference", "reference/glossary.html", None),
    ("docs/A11Y.md", "Reference", "reference/accessibility.html", None),
    # Engineering
    ("docs/architecture.md", "Engineering", "engineering/architecture.html", None),
    ("docs/DESIGN.md", "Engineering", "engineering/design.html", None),
    ("docs/INTEGRATIONS.md", "Engineering", "engineering/integrations.html", None),
    ("docs/TOOLCHAINS.md", "Engineering", "engineering/toolchains.html", None),
    ("docs/RELEASING.md", "Engineering", "engineering/releasing.html", None),
    ("docs/SITE-DEPLOYMENT.md", "Engineering", "engineering/site-deployment.html", None),
    ("docs/WEBOS.md", "Engineering", "engineering/webos.html", None),
    # Roadmaps and plans
    ("docs/ROADMAP.md", "Roadmaps and plans", "roadmap/roadmap.html", None),
    ("docs/TASKS.md", "Roadmaps and plans", "roadmap/tasks.html", None),
    ("docs/README.md", "Roadmaps and plans", "roadmap/docs-map.html", None),
    ("docs/audits/CREATIVE-EXTENSION-LIBRARY-AUDIT-2026-12-27.md", "Roadmaps and plans", "roadmap/creative-extension-audit.html", None),
    ("docs/planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md", "Roadmaps and plans", "roadmap/creative-extension-plan.html", None),
    ("docs/planning/RELEASE-ROADMAP-v0.4.9-to-v0.4.12-2026-12-27.md", "Roadmaps and plans", "roadmap/release-roadmap-v0.5.0.html", None),
    ("docs/planning/V0.4.13-DOCUMENTATION-OVERHAUL-PLAN-2026-12-27.md", "Roadmaps and plans", "roadmap/documentation-overhaul-v0.4.13.html", None),
    ("docs/planning/V0.5.0-PUBLIC-BETA-LAUNCH-PLAN-2026-12-27.md", "Roadmaps and plans", "roadmap/public-beta-launch-v0.5.0.html", None),
    ("docs/planning/V0.5.0-PUBLIC-BETA-ANNOUNCEMENT-DRAFT-2026-12-27.md", "Roadmaps and plans", "roadmap/public-beta-announcement-draft.html", None),
    ("docs/tasks/V0.5.0-PUBLIC-BETA-READINESS-TASKS-2026-12-27.md", "Roadmaps and plans", "roadmap/public-beta-readiness-tasks.html", None),
    ("docs/tasks/CREATIVE-EXTENSION-LIBRARY-TASKS-2026-12-27.md", "Roadmaps and plans", "roadmap/creative-extension-tasks.html", None),
    ("docs/history/CREATIVE-EXTENSION-LIBRARY-HANDOFF-2026-12-27.md", "Roadmaps and plans", "roadmap/creative-extension-handoff.html", None),
    # Project governance
    ("docs/CHANGELOG.md", "Project governance", "governance/changelog.html", None),
    ("docs/CONVENTIONS.md", "Project governance", "governance/conventions.html", None),
    ("docs/ATTRIBUTION.md", "Project governance", "governance/attribution.html", None),
    ("docs/BRAND-AND-ASSETS.md", "Project governance", "governance/brand-and-assets.html", None),
]

SOURCE_SET = {entry[0] for entry in CURATED_DOCS}


def slugify(text: str) -> str:
    slug = re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")
    return slug or "section"


def resolve_rel_path(source_rel: str, href: str) -> str | None:
    if href.startswith(("http://", "https://", "mailto:", "#", "data:")):
        return None
    clean = href.split("#", 1)[0].split("?", 1)[0]
    if not clean:
        return None
    base = Path(source_rel).parent
    resolved = (base / clean).as_posix()
    # Normalize ../ and ./
    parts: list[str] = []
    for part in resolved.split("/"):
        if part in ("", "."):
            continue
        if part == "..":
            if parts:
                parts.pop()
        else:
            parts.append(part)
    return "/".join(parts)


def rewrite_image_src(source_rel: str, src: str) -> str:
    if src.startswith(("http://", "https://", "data:")):
        return src
    name = Path(src).name
    if (OUT_DIR / "assets" / "screenshots" / name).exists():
        return f"assets/screenshots/{name}"
    resolved = resolve_rel_path(source_rel, src)
    if resolved and resolved.startswith("site/"):
        return f"../{resolved[5:]}"
    if resolved:
        return f"https://raw.githubusercontent.com/aliasfoxkde/FireCraft/main/{resolved}"
    return src


def render_inline(text: str, source_rel: str) -> str:
    tokens: list[str] = []

    def stash(fragment: str) -> str:
        idx = len(tokens)
        tokens.append(fragment)
        return f"\x00T{idx}\x00"

    # Images: ![alt](src)
    def repl_img(m: re.Match[str]) -> str:
        alt = html.escape(m.group(1), quote=True)
        src = html.escape(rewrite_image_src(source_rel, m.group(2).strip()), quote=True)
        return stash(
            f'<figure class="doc-figure"><img src="{src}" alt="{alt}" loading="lazy" />'
            + (f"<figcaption>{alt}</figcaption>" if m.group(1).strip() else "")
            + "</figure>"
        )

    text = re.sub(r"!\[([^\]]*)\]\(([^)]+)\)", repl_img, text)

    # Inline code: `code`
    text = re.sub(
        r"`([^`]+)`",
        lambda m: stash(f"<code>{html.escape(m.group(1))}</code>"),
        text,
    )

    # Links: [label](href)
    def repl_link(m: re.Match[str]) -> str:
        label_raw = m.group(1)
        href = m.group(2).strip()
        label = html.escape(label_raw)
        if href.startswith(("http://", "https://")):
            return stash(
                f'<a href="{html.escape(href, quote=True)}" target="_blank" rel="noopener noreferrer">{label}</a>'
            )
        if href.startswith("../extensions.html"):
            return stash(f'<a href="{html.escape(href, quote=True)}">{label}</a>')
        if href.startswith("#"):
            return stash(f'<a href="{html.escape(href, quote=True)}">{label}</a>')
        anchor = href.split("#", 1)[1] if "#" in href else ""
        resolved = resolve_rel_path(source_rel, href)
        if resolved and resolved in SOURCE_SET:
            target = f"#doc={resolved}" + (f"&section={anchor}" if anchor else "")
            return stash(
                f'<a href="{html.escape(target, quote=True)}" data-doc="{html.escape(resolved, quote=True)}">{label}</a>'
            )
        if resolved:
            gh = f"https://github.com/aliasfoxkde/FireCraft/blob/main/{resolved}"
            if anchor:
                gh += f"#{anchor}"
            return stash(
                f'<a href="{html.escape(gh, quote=True)}" target="_blank" rel="noopener noreferrer">{label}</a>'
            )
        return stash(f'<a href="{html.escape(href, quote=True)}">{label}</a>')

    text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", repl_link, text)

    escaped = html.escape(text)
    # Bold & italic
    escaped = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", escaped)
    escaped = re.sub(r"\*([^*]+)\*", r"<em>\1</em>", escaped)

    for idx, frag in enumerate(tokens):
        escaped = escaped.replace(f"\x00T{idx}\x00", frag)
    return escaped


def parse_table_row(line: str) -> list[str]:
    stripped = line.strip()
    if stripped.startswith("|"):
        stripped = stripped[1:]
    if stripped.endswith("|"):
        stripped = stripped[:-1]
    return [cell.strip() for cell in stripped.split("|")]


def is_table_sep(line: str) -> bool:
    s = line.strip()
    return "|" in s and bool(re.fullmatch(r"[\s|:-]+", s))


def markdown_to_html(
    md: str,
    source_rel: str,
    fallback_figure: tuple[str, str] | None = None,
) -> tuple[str, str, str]:
    lines = md.replace("\r\n", "\n").split("\n")
    out: list[str] = []
    title = ""
    excerpt = ""
    has_image = "![" in md
    figure_injected = False
    i = 0

    def maybe_inject_figure() -> None:
        nonlocal figure_injected
        if not has_image and not figure_injected and fallback_figure:
            fname, caption = fallback_figure
            if (OUT_DIR / "assets" / "screenshots" / fname).exists():
                cap = html.escape(caption)
                out.append(
                    f'<figure class="doc-figure"><img src="assets/screenshots/{fname}" '
                    f'alt="{cap}" loading="lazy" /><figcaption>{cap}</figcaption></figure>'
                )
            figure_injected = True

    while i < len(lines):
        line = lines[i]
        stripped = line.strip()

        if not stripped:
            i += 1
            continue

        # Fenced code block
        if stripped.startswith("```"):
            lang = stripped[3:].strip()
            code_lines: list[str] = []
            i += 1
            while i < len(lines) and not lines[i].strip().startswith("```"):
                code_lines.append(lines[i])
                i += 1
            i += 1
            cls = f' class="language-{html.escape(lang, quote=True)}"' if lang else ""
            out.append(f"<pre><code{cls}>{html.escape(chr(10).join(code_lines))}</code></pre>")
            continue

        # Horizontal rule
        if re.fullmatch(r"(-{3,}|\*{3,}|_{3,})", stripped):
            out.append("<hr />")
            i += 1
            continue

        # Heading
        hm = re.match(r"^(#{1,6})\s+(.*)$", stripped)
        if hm:
            level = len(hm.group(1))
            raw_heading = hm.group(2).strip()
            if level == 1 and not title:
                title = re.sub(r"[`*_]", "", raw_heading)
                i += 1
                continue
            hid = slugify(raw_heading)
            out.append(f'<h{level} id="{hid}">{render_inline(raw_heading, source_rel)}</h{level}>')
            i += 1
            continue

        # Blockquote
        if stripped.startswith(">"):
            bq: list[str] = []
            while i < len(lines) and lines[i].strip().startswith(">"):
                bq.append(lines[i].strip().lstrip(">").strip())
                i += 1
            out.append(f"<blockquote><p>{render_inline(' '.join(bq), source_rel)}</p></blockquote>")
            continue

        # Table
        if "|" in line and i + 1 < len(lines) and is_table_sep(lines[i + 1]):
            headers = parse_table_row(line)
            i += 2
            rows: list[list[str]] = []
            while i < len(lines) and "|" in lines[i] and lines[i].strip():
                rows.append(parse_table_row(lines[i]))
                i += 1
            thead = "".join(f"<th>{render_inline(c, source_rel)}</th>" for c in headers)
            tbody = "".join(
                "<tr>" + "".join(f"<td>{render_inline(c, source_rel)}</td>" for c in r) + "</tr>"
                for r in rows
            )
            out.append(f"<table><thead><tr>{thead}</tr></thead><tbody>{tbody}</tbody></table>")
            continue

        # Unordered list
        if re.match(r"^[-*+]\s+", stripped):
            items: list[str] = []
            while i < len(lines) and re.match(r"^\s*[-*+]\s+", lines[i]):
                items.append(re.sub(r"^\s*[-*+]\s+", "", lines[i]).strip())
                i += 1
            out.append("<ul>" + "".join(f"<li>{render_inline(it, source_rel)}</li>" for it in items) + "</ul>")
            continue

        # Ordered list
        if re.match(r"^\d+\.\s+", stripped):
            items = []
            while i < len(lines) and re.match(r"^\s*\d+\.\s+", lines[i]):
                items.append(re.sub(r"^\s*\d+\.\s+", "", lines[i]).strip())
                i += 1
            out.append("<ol>" + "".join(f"<li>{render_inline(it, source_rel)}</li>" for it in items) + "</ol>")
            continue

        # Standalone image line
        if re.fullmatch(r"!\[[^\]]*\]\([^)]+\)", stripped):
            out.append(render_inline(stripped, source_rel))
            i += 1
            continue

        # Paragraph
        para: list[str] = []
        while i < len(lines):
            cur = lines[i].strip()
            if (
                not cur
                or cur.startswith(("#", ">", "```"))
                or re.fullmatch(r"(-{3,}|\*{3,}|_{3,})", cur)
                or re.match(r"^[-*+]\s+", cur)
                or re.match(r"^\d+\.\s+", cur)
                or ("|" in lines[i] and i + 1 < len(lines) and is_table_sep(lines[i + 1]))
                or re.fullmatch(r"!\[[^\]]*\]\([^)]+\)", cur)
            ):
                break
            para.append(cur)
            i += 1
        joined = " ".join(para)
        if not excerpt:
            plain = re.sub(r"[`*_]", "", re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", joined))
            excerpt = plain[:180].rstrip()
        out.append(f"<p>{render_inline(joined, source_rel)}</p>")
        maybe_inject_figure()

    maybe_inject_figure()
    if not title:
        title = Path(source_rel).stem.replace("-", " ").replace("_", " ").title()
    if not excerpt:
        excerpt = title
    return title, excerpt, "\n".join(out)


def build() -> None:
    CONTENT_DIR.mkdir(parents=True, exist_ok=True)
    catalog: list[dict[str, str]] = []
    missing: list[str] = []

    for source_rel, section, route, fallback_figure in CURATED_DOCS:
        src_path = ROOT / source_rel
        if not src_path.exists():
            missing.append(source_rel)
            continue
        md = src_path.read_text(encoding="utf-8", errors="replace")
        title, excerpt, rendered = markdown_to_html(md, source_rel, fallback_figure)
        dest = CONTENT_DIR / route
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(rendered + "\n", encoding="utf-8")
        search_text = re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", rendered)).lower()[:1600]
        catalog.append(
            {
                "source": source_rel,
                "route": route,
                "title": title,
                "excerpt": excerpt,
                "section": section,
                "search": search_text,
            }
        )

    (OUT_DIR / "catalog.json").write_text(
        json.dumps(catalog, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    print(f"Built {len(catalog)} documentation pages -> {OUT_DIR / 'catalog.json'}")
    if missing:
        print(f"Skipped {len(missing)} missing files: {', '.join(missing)}")


if __name__ == "__main__":
    build()
