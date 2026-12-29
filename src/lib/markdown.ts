// Turns formatted text, as Word, a browser or a mail program puts it on the clipboard,
// into Markdown. Runs on a document that is never shown, so nothing in it is loaded.
const BLOCK = new Set(["P", "DIV", "H1", "H2", "H3", "H4", "H5", "H6", "UL", "OL", "LI", "TABLE", "PRE", "BLOCKQUOTE", "HR", "SECTION", "ARTICLE", "HEADER", "FOOTER", "MAIN", "ASIDE", "FIGURE", "DL", "DT", "DD", "TR", "TBODY", "THEAD", "FORM", "CENTER"]);
const SKIP = new Set(["SCRIPT", "STYLE", "META", "LINK", "TITLE", "HEAD", "IMG", "SVG", "BUTTON", "NOSCRIPT", "TEMPLATE"]);
const escape = (s: string) => s.replace(/([\\`*[\]])/g, "\\$1").replace(/(^|\s)_|_(?=\s|$)/g, (m) => m.replace("_", "\\_"));
/** A line that would start a list or a heading by accident. */
const lineStart = (s: string) => s.replace(/^(#{1,6}\s|[-+>]\s)/, "\\$1").replace(/^(\d+)([.)]\s)/, "$1\\$2");

type Look = { b: boolean; i: boolean };
function lookOf(e: HTMLElement, at: Look): Look {
  const w = e.style?.fontWeight, s = e.style?.fontStyle, t = e.tagName;
  return {
    b: w ? w === "bold" || w === "bolder" || +w >= 600 : at.b || t === "B" || t === "STRONG",
    i: s ? s === "italic" || s === "oblique" : at.i || t === "I" || t === "EM" || t === "CITE",
  };
}
type Piece = { t: string; b: boolean; i: boolean; raw?: boolean };
function pieces(n: Node, at: Look, out: Piece[]) {
  if (n.nodeType === 3) { out.push({ t: (n.nodeValue ?? "").replace(/[ \t\r\n\u00a0]+/g, " "), ...at }); return; }
  if (n.nodeType !== 1) return;
  const e = n as HTMLElement;
  if (SKIP.has(e.tagName.toUpperCase()) || /mso-list:\s*ignore/i.test(e.getAttribute("style") ?? "") || e.style?.display === "none") return;
  if (e.tagName === "BR") { out.push({ t: "\n", b: false, i: false, raw: true }); return; }
  if (e.tagName === "CODE" || e.tagName === "KBD" || e.tagName === "TT") { const t = (e.textContent ?? "").replace(/\s+/g, " ").trim(); if (t) out.push({ t: `\`${t.replace(/`/g, "'")}\``, b: false, i: false, raw: true }); return; }
  const look = lookOf(e, at), href = e.tagName === "A" ? e.getAttribute("href") ?? "" : "";
  if (/^https?:\/\//i.test(href)) {
    const words = inline(e, { b: false, i: false }).trim();
    if (words) out.push({ t: words === escape(href) ? href : `[${words}](${href.replace(/\)/g, "%29").replace(/\s/g, "%20")})`, ...look, raw: true });
    return;
  }
  e.childNodes.forEach((c) => pieces(c, look, out));
}
/** The words inside one block, with bold, italic, code and links. */
function inline(n: Node, at: Look = { b: false, i: false }): string {
  const all: Piece[] = [];
  n.childNodes.forEach((c) => pieces(c, at, all));
  // Neighbours that look the same are joined, so "**a****b**" cannot happen.
  const joined: Piece[] = [];
  for (const p of all) {
    if (!p.t) continue;
    const t = p.raw ? p.t : escape(p.t), last = joined.at(-1);
    if (last && t !== "\n" && last.t !== "\n" && (!t.trim() || (last.b === p.b && last.i === p.i))) last.t += t; else joined.push({ ...p, t });
  }
  return joined.map(({ t, b, i }) => {
    const mark = (b ? "**" : "") + (i ? "*" : ""), core = t.trim();
    if (!mark || !core) return t;
    return t.slice(0, t.length - t.trimStart().length) + mark + core + mark.split("").reverse().join("") + t.slice(t.trimEnd().length);
  }).join("").replace(/ *\n */g, "  \n").replace(/ {2,}(?!\n)/g, " ");
}
const hasBlocks = (e: Element): boolean => [...e.children].some((c) => BLOCK.has(c.tagName) || hasBlocks(c));

function list(e: Element, deep: number, out: string[]) {
  let n = +(e.getAttribute("start") ?? 1) || 1;
  const pad = "  ".repeat(deep);
  for (const li of e.children) {
    if (li.tagName === "UL" || li.tagName === "OL") { list(li, deep + 1, out); continue; }
    if (li.tagName !== "LI") continue;
    const own = li.cloneNode(true) as Element, inner = [...li.querySelectorAll("ul,ol")].filter((x) => x.parentElement?.closest("ul,ol") === e);
    own.querySelectorAll("ul,ol").forEach((x) => x.remove());
    const box = own.querySelector<HTMLInputElement>('input[type="checkbox"]'), words = inline(own).replace(/\s*\n\s*/g, " ").trim();
    out.push(`${pad}${e.tagName === "OL" ? `${n++}.` : "-"} ${box ? (box.hasAttribute("checked") ? "[x] " : "[ ] ") : ""}${words}`);
    inner.forEach((x) => list(x, deep + 1, out));
  }
}
function table(e: Element): string {
  const rows = [...e.querySelectorAll("tr")].filter((r) => r.closest("table") === e).map((r) => [...r.children].filter((c) => /^T[DH]$/.test(c.tagName)).map((c) => inline(c).replace(/\s*\n\s*/g, " ").trim().replace(/\|/g, "\\|")));
  const wide = Math.max(0, ...rows.map((r) => r.length)), full = rows.filter((r) => r.some(Boolean));
  if (!full.length) return "";
  // A table of one cell is only a frame around text.
  if (wide === 1) return full.map((r) => r[0]).join("\n\n");
  const line = (r: string[]) => `| ${Array.from({ length: wide }, (_, i) => r[i] ?? "").join(" | ")} |`;
  return [line(full[0]), line(Array(wide).fill("---")), ...full.slice(1).map(line)].join("\n");
}
function blocks(e: Element, out: string[]) {
  let loose: Node[] = [];
  const flush = () => { if (!loose.length) return; const p = document.createElement("p"); loose.forEach((n) => p.appendChild(n.cloneNode(true))); loose = []; const t = inline(p).trim(); if (t) out.push(lineStart(t)); };
  for (const n of e.childNodes) {
    const t = (n as Element).tagName?.toUpperCase();
    if (!t || (!BLOCK.has(t) && !hasBlocks(n as Element))) { if (!t || !SKIP.has(t)) loose.push(n); continue; }
    flush();
    const x = n as HTMLElement;
    if (SKIP.has(t)) continue;
    if (/^H[1-6]$/.test(t)) { const w = inline(x).replace(/\s*\n\s*/g, " ").replace(/\*\*/g, "").trim(); if (w) out.push(`${"#".repeat(+t[1])} ${w}`); }
    else if (t === "UL" || t === "OL") { const l: string[] = []; list(x, 0, l); if (l.length) out.push(l.join("\n")); }
    else if (t === "TABLE") { const w = table(x); if (w) out.push(w); }
    else if (t === "PRE") out.push("```\n" + (x.textContent ?? "").replace(/\s+$/, "") + "\n```");
    else if (t === "HR") out.push("---");
    else if (t === "BLOCKQUOTE") { const l: string[] = []; blocks(x, l); if (l.length) out.push(l.join("\n\n").split("\n").map((s) => (s ? `> ${s}` : ">")).join("\n")); }
    else if (hasBlocks(x)) blocks(x, out);
    else {
      const words = inline(x).trim();
      if (!words) continue;
      // Word writes list items as paragraphs of their own.
      const level = /mso-list:[^;]*level(\d)/i.exec(x.getAttribute("style") ?? "")?.[1];
      if (level && /^Mso(?!Heading)/i.test(x.className || "Mso")) {
        const sign = /mso-list:\s*ignore[^>]*>([^<]*)/i.exec(x.innerHTML)?.[1]?.trim() ?? "", number = /^\d+/.exec(sign)?.[0];
        const item = `${"  ".repeat(+level - 1)}${number ? `${number}.` : "-"} ${words.replace(/\s*\n\s*/g, " ")}`, before = out.at(-1);
        if (before && /^\s*(-|\d+\.) /.test(before.split("\n").at(-1)!)) out[out.length - 1] = `${before}\n${item}`; else out.push(item);
      } else out.push(lineStart(words));
    }
  }
  flush();
}
export function fromHtml(html: string): string {
  const out: string[] = [];
  blocks(new DOMParser().parseFromString(html, "text/html").body, out);
  return out.join("\n\n").replace(/\n{3,}/g, "\n\n").trim();
}
/** Whether formatted text says more than the same text without its format. */
export const worthIt = (html: string) => /<(h[1-6]|ul|ol|table|b|strong|i|em|a\s|pre|blockquote)\b/i.test(html) || /mso-list|font-weight:\s*(bold|[6-9]00)/i.test(html);
/** A name for the file: the first heading, or else the first words. */
export function nameOf(md: string): string {
  const l = /^#{1,6}\s+(.+)$/m.exec(md)?.[1] ?? md.split("\n").find((x) => x.trim()) ?? "";
  return l.replace(/\[([^\]]+)\]\([^)]*\)/g, "$1").replace(/[*`#\\|>[\]]/g, "").replace(/^[-\s]+/, "").trim().slice(0, 60).trim();
}
