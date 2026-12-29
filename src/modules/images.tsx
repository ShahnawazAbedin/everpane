// Image Studio. The canvas shows a screen-sized preview of the source and the
// real encoded result. Every size shown is measured from that result.
import { Columns2, Crop, FileInput, FlipHorizontal2, FlipVertical2, FolderOpen, ImagePlus, Images as ImagesIcon, Info, Maximize, Minimize2, Minus, Pause, Play, Plus, RefreshCw, RotateCcw, RotateCw, Ruler, Save, Scaling, Trash2, X, type LucideIcon } from "lucide-react";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { Btn, Check, Empty, Label, Meter, Note, Tag } from "../components/ui";
import { baseName, call, change, fmtSize, folderOf, IMAGE_TYPES, on, pickFiles, pickFolder, picture, toast, useFileDrop, type Row } from "../lib/core";

type Box = { x: number; y: number; width: number; height: number };
type Recipe = { rotate: number; flip_h: boolean; flip_v: boolean; crop: Box | null; resize: { width: number | null; height: number | null; mode: "exact" | "fit" | "percent"; enlarge: boolean } | null; format: string | null; quality: number; lossless: boolean; png_effort: number; target_bytes: number | null; allow_smaller: boolean; keep_metadata: boolean; dpi: number | null };
const NEW: Recipe = { rotate: 0, flip_h: false, flip_v: false, crop: null, resize: null, format: null, quality: 82, lossless: false, png_effort: 2, target_bytes: null, allow_smaller: false, keep_metadata: false, dpi: null };
type Tool = "resize" | "compress" | "convert" | "crop" | "rotate" | "flip" | "dimensions" | "metadata" | "batch";
const TOOLS: [Tool, string, LucideIcon][] = [["resize", "Resize", Scaling], ["compress", "Compress", Minimize2], ["convert", "Convert", RefreshCw], ["crop", "Crop", Crop], ["rotate", "Rotate", RotateCw], ["flip", "Flip", FlipHorizontal2], ["dimensions", "Dimensions", Ruler], ["metadata", "Metadata", Info], ["batch", "Batch", ImagesIcon]];
const FORMATS = ["jpg", "png", "webp", "bmp", "tiff"];
const TARGETS: [string, number][] = [["50 KB", 50 * 1024], ["100 KB", 100 * 1024], ["200 KB", 200 * 1024], ["500 KB", 500 * 1024], ["1 MB", 1024 * 1024]];
type Item = { id: string; path: string; name: string; size?: number; format?: string; dims?: string; status: string; output?: string; outcome?: Row; error?: string };

/** Turns and mirrors the preview exactly like the real export does. */
async function orient(url: string, r: Recipe): Promise<{ url: string; w: number; h: number }> {
  const img = new Image();
  img.src = url;
  await img.decode();
  const turn = ((r.rotate % 360) + 360) % 360, side = turn % 180 !== 0;
  const w = side ? img.naturalHeight : img.naturalWidth, h = side ? img.naturalWidth : img.naturalHeight;
  if (!turn && !r.flip_h && !r.flip_v) return { url, w, h };
  const c = new OffscreenCanvas(w, h), g = c.getContext("2d")!;
  g.translate(w / 2, h / 2);
  g.scale(r.flip_h ? -1 : 1, r.flip_v ? -1 : 1);
  g.rotate((turn * Math.PI) / 180);
  g.drawImage(img, -img.naturalWidth / 2, -img.naturalHeight / 2);
  return { url: URL.createObjectURL(await c.convertToBlob({ type: "image/png" })), w, h };
}

function CropBox({ box, max, view, ratio, onChange }: { box: Box; max: { w: number; h: number }; view: { x: number; y: number; z: number }; ratio: number | null; onChange: (b: Box) => void }) {
  const drag = (part: string) => (e: React.PointerEvent) => {
    e.stopPropagation(); e.preventDefault();
    const s = { ...box }, sx = e.clientX, sy = e.clientY;
    const move = (m: PointerEvent) => {
      const dx = (m.clientX - sx) / view.z, dy = (m.clientY - sy) / view.z;
      if (part === "move") return onChange({ ...s, x: Math.round(Math.max(0, Math.min(max.w - s.width, s.x + dx))), y: Math.round(Math.max(0, Math.min(max.h - s.height, s.y + dy))) });
      const left = part.includes("w"), top = part.includes("n");
      const ax = left ? s.x + s.width : s.x, ay = top ? s.y + s.height : s.y; // the opposite corner stays
      let w = Math.max(8, Math.min(left ? ax : max.w - ax, s.width + (left ? -dx : dx))), h = Math.max(8, Math.min(top ? ay : max.h - ay, s.height + (top ? -dy : dy)));
      if (ratio) { if (w / h > ratio) w = h * ratio; else h = w / ratio; }
      w = Math.round(w); h = Math.round(h);
      onChange({ x: Math.max(0, Math.round(left ? ax - w : ax)), y: Math.max(0, Math.round(top ? ay - h : ay)), width: w, height: h });
    };
    const up = () => { removeEventListener("pointermove", move); removeEventListener("pointerup", up); removeEventListener("pointercancel", up); };
    addEventListener("pointermove", move); addEventListener("pointerup", up); addEventListener("pointercancel", up);
  };
  const key = (e: React.KeyboardEvent) => {
    const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (!d) return;
    e.preventDefault();
    const n = e.shiftKey ? 10 : 1;
    onChange({ ...box, x: Math.max(0, Math.min(max.w - box.width, box.x + d[0] * n)), y: Math.max(0, Math.min(max.h - box.height, box.y + d[1] * n)) });
  };
  return (
    <div className="crop" tabIndex={0} role="group" aria-label="Crop area, move with arrow keys" onKeyDown={key} onPointerDown={drag("move")} style={{ left: view.x + box.x * view.z, top: view.y + box.y * view.z, width: box.width * view.z, height: box.height * view.z }}>
      {["nw", "ne", "sw", "se"].map((p) => <i key={p} onPointerDown={drag(p)} style={{ [p.includes("n") ? "top" : "bottom"]: -7, [p.includes("w") ? "left" : "right"]: -7, cursor: p === "nw" || p === "se" ? "nwse-resize" : "nesw-resize" }} />)}
    </div>
  );
}

export default function ImageStudio() {
  const [items, setItems] = useState<Item[]>([]), [at, setAt] = useState<string | null>(null), [tool, setTool] = useState<Tool>("resize"), [r, setR] = useState<Recipe>(NEW);
  const [info, setInfo] = useState<Row | null>(null), [src, setSrc] = useState<string | null>(null), [base, setBase] = useState<{ url: string; w: number; h: number } | null>(null);
  const [out, setOut] = useState<Row | null>(null), [after, setAfter] = useState<string | null>(null), [busy, setBusy] = useState(false), [error, setError] = useState<string | null>(null);
  const [compare, setCompare] = useState(false), [split, setSplit] = useState(0.5), [ratio, setRatio] = useState<number | null>(null), [lock, setLock] = useState(true), [custom, setCustom] = useState("");
  const [dir, setDir] = useState<string | null>(null), [suffix, setSuffix] = useState("-edited"), [running, setRunning] = useState(false), [paused, setPaused] = useState(false);
  const stage = useRef<HTMLDivElement>(null), [view, setView] = useState({ x: 0, y: 0, z: 1 }), [fit, setFit] = useState(true), [size, setSize] = useState({ w: 1, h: 1 });
  const item = items.find((i) => i.id === at), dpr = window.devicePixelRatio || 1;
  const patch = (p: Partial<Recipe>) => setR((o) => ({ ...o, ...p }));

  const add = useCallback(async (paths: string[]) => {
    const good = paths.filter((p) => IMAGE_TYPES.includes(p.split(".").pop()!.toLowerCase()));
    if (good.length < paths.length) toast(`${paths.length - good.length} file${paths.length - good.length > 1 ? "s are" : " is"} not a supported picture. Everpane opens JPG, PNG, WebP, BMP and TIFF.`, "bad");
    const fresh: Item[] = good.map((path) => ({ id: crypto.randomUUID(), path, name: baseName(path), status: "ready" }));
    if (!fresh.length) return;
    setItems((o) => [...o, ...fresh.filter((f) => !o.some((x) => x.path === f.path))]);
    setAt((a) => a ?? fresh[0].id);
    if (fresh.length > 1) setTool("batch");
    for (const f of fresh) call("image.info", { path: f.path }).then((i) => setItems((o) => o.map((x) => (x.id === f.id ? { ...x, size: i.size, format: i.format, dims: `${i.width} × ${i.height}` } : x))), (e) => setItems((o) => o.map((x) => (x.id === f.id ? { ...x, status: "failed", error: e.message } : x))));
  }, []);
  const over = useFileDrop(add);
  const choose = () => pickFiles("Pictures", IMAGE_TYPES).then(add);

  // Leaving the module frees the picture held in memory.
  useEffect(() => () => { call("cancel", { job: "render" }); call("image.release"); }, []);
  useEffect(() => on("image", (e) => {
    if (e.finished) { setRunning(false); setPaused(false); return; }
    setItems((o) => o.map((x) => (x.id === e.id ? { ...x, status: e.status, output: e.output, outcome: e.outcome, error: e.error } : x)));
  }), []);

  // Source: details and preview.
  useEffect(() => {
    setInfo(null); setSrc(null); setOut(null); setError(null); setFit(true);
    patch({ rotate: 0, flip_h: false, flip_v: false, crop: null });
    if (!item) return;
    let live = true, url: string | null = null;
    call("image.info", { path: item.path }).then((i) => live && setInfo(i), (e) => live && setError(e.message));
    picture(item.path, 2048).then((u) => { url = u; if (live) setSrc(u); else URL.revokeObjectURL(u); }, () => {});
    return () => { live = false; if (url) URL.revokeObjectURL(url); };
  }, [item?.path]);
  useEffect(() => {
    if (!src) return setBase(null);
    let live = true, made: string | null = null;
    orient(src, r).then((b) => { if (b.url !== src) made = b.url; if (live) setBase(b); else if (made) URL.revokeObjectURL(made); });
    return () => { live = false; if (made) URL.revokeObjectURL(made); };
  }, [src, r.rotate, r.flip_h, r.flip_v]);

  // Result: rendered for real, shortly after the last change.
  const key = JSON.stringify(r);
  useEffect(() => {
    if (!item || !info) return;
    let live = true;
    setBusy(true);
    const t = setTimeout(async () => {
      try {
        const o = await call("image.render", { path: item.path, recipe: r });
        if (!live) return;
        const u = await picture(null);
        if (!live) return URL.revokeObjectURL(u);
        setAfter((old) => { if (old) URL.revokeObjectURL(old); return u; });
        setOut(o); setError(null); setBusy(false);
      } catch (e: any) { if (live && e.code !== "cancelled") { setError(e.message); setBusy(false); } }
    }, 280);
    return () => { live = false; clearTimeout(t); };
  }, [item?.path, info, key]);
  useEffect(() => () => { setAfter((u) => { if (u) URL.revokeObjectURL(u); return null; }); }, [item?.path]);

  // Full size of the turned source, in real pixels.
  const side = r.rotate % 180 !== 0, full = info ? { w: side ? info.height : info.width, h: side ? info.width : info.height } : { w: 1, h: 1 };
  const cropping = tool === "crop" && !!info && !!base;
  const frame = cropping || !out ? full : { w: out.width as number, h: out.height as number };
  const crop = r.crop ?? { x: 0, y: 0, width: full.w, height: full.h };

  useLayoutEffect(() => {
    if (!stage.current) return;
    const o = new ResizeObserver(([e]) => setSize({ w: e.contentRect.width, h: e.contentRect.height }));
    o.observe(stage.current);
    return () => o.disconnect();
  }, [!!item]);
  useLayoutEffect(() => {
    if (!fit) return;
    const pad = cropping ? 40 : 24, z = Math.min((size.w - pad * 2) / frame.w, (size.h - pad * 2) / frame.h, 1 / dpr);
    setView({ z: Math.max(z, 0.001), x: (size.w - frame.w * z) / 2, y: (size.h - frame.h * z) / 2 });
  }, [fit, size.w, size.h, frame.w, frame.h, cropping]);
  const zoomTo = (z: number, cx = size.w / 2, cy = size.h / 2) => { setFit(false); setView((v) => { const n = Math.max(0.01, Math.min(16, z)); return { z: n, x: cx - ((cx - v.x) / v.z) * n, y: cy - ((cy - v.y) / v.z) * n }; }); };
  useEffect(() => {
    const el = stage.current;
    if (!el) return;
    const wheel = (e: WheelEvent) => { e.preventDefault(); const b = el.getBoundingClientRect(); setFit(false); if (e.ctrlKey || !e.shiftKey) setView((v) => { const n = Math.max(0.01, Math.min(16, v.z * Math.exp(-e.deltaY * 0.0015))), cx = e.clientX - b.left, cy = e.clientY - b.top; return { z: n, x: cx - ((cx - v.x) / v.z) * n, y: cy - ((cy - v.y) / v.z) * n }; }); else setView((v) => ({ ...v, x: v.x - e.deltaY })); };
    el.addEventListener("wheel", wheel, { passive: false });
    return () => el.removeEventListener("wheel", wheel);
  }, [!!item]);
  const pan = (e: React.PointerEvent) => {
    if (e.button > 1) return;
    const sx = e.clientX, sy = e.clientY, v = view;
    document.body.classList.add("grabbing");
    const move = (m: PointerEvent) => { setFit(false); setView({ ...v, x: v.x + m.clientX - sx, y: v.y + m.clientY - sy }); };
    const up = () => { document.body.classList.remove("grabbing"); removeEventListener("pointermove", move); removeEventListener("pointerup", up); };
    addEventListener("pointermove", move); addEventListener("pointerup", up);
  };
  const divide = (e: React.PointerEvent) => {
    e.stopPropagation();
    const b = stage.current!.getBoundingClientRect();
    const move = (m: PointerEvent) => setSplit(Math.max(0.02, Math.min(0.98, (m.clientX - b.left) / b.width)));
    const up = () => { removeEventListener("pointermove", move); removeEventListener("pointerup", up); };
    addEventListener("pointermove", move); addEventListener("pointerup", up);
  };

  const turn = (deg: number) => patch({ rotate: (r.rotate + deg + 360) % 360, crop: null });
  const setDims = (k: "width" | "height", v: string) => {
    const n = v ? Math.max(1, Math.min(30000, Math.round(+v))) : null, shape = crop.width / crop.height;
    const now = r.resize?.mode === "exact" ? r.resize : { width: out?.width ?? crop.width, height: out?.height ?? crop.height };
    const next = { width: now.width, height: now.height, [k]: n } as { width: number | null; height: number | null };
    if (lock && n) { if (k === "width") next.height = Math.max(1, Math.round(n / shape)); else next.width = Math.max(1, Math.round(n * shape)); }
    patch({ resize: next.width || next.height ? { ...next, mode: "exact", enlarge: true } : null });
  };
  const setCropRatio = (v: number | null) => {
    setRatio(v);
    if (!v) return;
    let w = full.w, h = Math.round(w / v);
    if (h > full.h) { h = full.h; w = Math.round(h * v); }
    patch({ crop: { x: Math.round((full.w - w) / 2), y: Math.round((full.h - h) / 2), width: w, height: h } });
  };
  const fmt = r.format ?? (info?.format ?? "").toLowerCase(), lossy = fmt === "jpg" || (fmt === "webp" && !r.lossless);
  const save = async () => { const p = await change<string>("image.save", { dir, suffix }); if (typeof p === "string") toast(`Saved as ${baseName(p)}`, "good", { label: "Show in folder", run: () => change("reveal", { path: p }) }); };

  const batchable = items.filter((i) => i.status !== "done" && i.status !== "working");
  const runBatch = async () => {
    setItems((o) => o.map((x) => (x.status === "done" ? x : { ...x, status: "waiting", error: undefined })));
    // Crop, turn and exact dimensions belong to one picture; the box size is kept as a limit.
    const recipe = { ...r, rotate: 0, flip_h: false, flip_v: false, crop: null, resize: r.resize?.mode === "exact" ? { ...r.resize, mode: "fit", enlarge: false } : r.resize };
    try { await call("image.batch", { items: batchable.map((i) => [i.id, i.path]), recipe, dir, suffix }); setRunning(true); } catch (e: any) { toast(e.message, "bad"); setItems((o) => o.map((x) => (x.status === "waiting" ? { ...x, status: "ready" } : x))); }
  };
  const remove = (id: string) => { const left = items.filter((i) => i.id !== id); setItems(left); if (id === at) setAt(left[0]?.id ?? null); };
  const summary = useMemo(() => { const d = items.filter((i) => i.outcome); return { n: d.length, before: d.reduce((a, i) => a + i.outcome!.original_size, 0), after: d.reduce((a, i) => a + i.outcome!.size, 0) }; }, [items]);

  if (!items.length) return (
    <><div className="head"><h1>Image Studio</h1></div>
      <div className={`drop ${over ? "over" : ""}`}><Empty icon={ImagePlus} title="Drop pictures here" action={<Btn kind="primary" onClick={choose}>Choose pictures</Btn>}>JPG, PNG, WebP, BMP and TIFF. Everything happens on this PC, and your originals are never changed.</Empty></div></>
  );

  const before = { left: view.x - crop.x * (frame.w / crop.width) * view.z, top: view.y - crop.y * (frame.h / crop.height) * view.z, sx: (full.w / (base?.w ?? 1)) * (frame.w / crop.width) * view.z, sy: (full.h / (base?.h ?? 1)) * (frame.h / crop.height) * view.z };
  const cut = compare ? size.w * split : 0, showBefore = compare && !cropping && !!base && !!out;
  const saved = out ? 1 - out.size / out.original_size : 0;

  return (
    <>
      <div className="head"><h1>Image Studio</h1><div className="right"><Btn icon={ImagePlus} onClick={choose}>Add pictures</Btn></div></div>
      <div className="studio">
        <div className="tools" role="toolbar" aria-label="Tools">{TOOLS.map(([k, l, I]) => <button key={k} type="button" className="nav" aria-current={tool === k ? "page" : undefined} onClick={() => { setTool(k); setFit(true); }}><I size={15} /><span>{l}</span>{k === "batch" && items.length > 1 && <span className="n">{items.length}</span>}</button>)}</div>

        <div className="stage">
          {tool === "batch" ? (
            <div className="list" style={{ overflow: "auto", flex: 1 }}>
              {items.map((i) => (
                <div key={i.id} className="row" style={{ minHeight: 44 }}>
                  <span className="main"><a href="#open" className="quiet-link" onClick={(e) => { e.preventDefault(); setAt(i.id); setTool("compress"); }}>{i.name}</a><div className="meta" style={{ overflow: "hidden", textOverflow: "ellipsis" }}>{i.status === "failed" ? i.error : i.output ? `Saved as ${baseName(i.output)} in ${folderOf(i.output)}` : [i.dims, i.format].filter(Boolean).join(", ")}</div></span>
                  <span className="meta">{i.size != null && fmtSize(i.size)}{i.outcome && ` to ${fmtSize(i.outcome.size)}`}</span>
                  {i.outcome?.target_met === false && <Tag tone="amber">Above target</Tag>}
                  {i.status === "working" ? <span className="busy" role="status" aria-label="Working" /> : <Tag tone={{ done: "green", failed: "red", cancelled: "amber" }[i.status] ?? ""}>{{ ready: "Ready", waiting: "Waiting", done: "Done", failed: "Failed", cancelled: "Cancelled" }[i.status]}</Tag>}
                  {i.output && <Btn icon={FolderOpen} kind="small plain" tip="Show in folder" onClick={() => change("reveal", { path: i.output })} />}
                  <Btn icon={X} kind="small plain" tip="Remove from this list" disabled={running} onClick={() => remove(i.id)} />
                </div>
              ))}
            </div>
          ) : (
            <div ref={stage} className={`canvas ${cropping ? "" : "pan"}`} onPointerDown={pan} onDoubleClick={() => setFit(true)}>
              {cropping ? <><img alt="" src={base!.url} style={{ transform: `translate(${view.x}px,${view.y}px) scale(${(full.w / base!.w) * view.z},${(full.h / base!.h) * view.z})` }} /><CropBox box={crop} max={full} view={view} ratio={ratio} onChange={(b) => patch({ crop: b })} /></>
                : <>
                  <div className="paper" style={{ left: view.x, top: view.y, width: frame.w * view.z, height: frame.h * view.z }} />
                  <div className="half" style={showBefore ? { clipPath: `inset(0 0 0 ${cut}px)` } : undefined}>{after && out ? <img alt="Result" src={after} style={{ width: out.width, height: out.height, transform: `translate(${view.x}px,${view.y}px) scale(${view.z})`, imageRendering: view.z * dpr >= 3 ? "pixelated" : undefined }} /> : base && <img alt="Original" src={base.url} style={{ transform: `translate(${view.x}px,${view.y}px) scale(${(full.w / base.w) * view.z},${(full.h / base.h) * view.z})` }} />}</div>
                  {showBefore && <div className="half" style={{ clipPath: `inset(0 ${size.w - cut}px 0 0)` }}><div style={{ position: "absolute", left: view.x, top: view.y, width: frame.w * view.z, height: frame.h * view.z, overflow: "hidden" }}><img alt="Original" src={base!.url} style={{ transform: `translate(${before.left - view.x}px,${before.top - view.y}px) scale(${before.sx},${before.sy})` }} /></div></div>}
                  {showBefore && <><span className="label" style={{ left: 10 }}>Before, {fmtSize(out!.original_size)}</span><span className="label" style={{ right: 10 }}>After, {fmtSize(out!.size)}</span><div className="divider" style={{ left: cut }} onPointerDown={divide} role="slider" aria-label="Compare" aria-valuenow={Math.round(split * 100)} tabIndex={0} onKeyDown={(e) => { if (e.key === "ArrowLeft") setSplit(Math.max(0.02, split - 0.05)); if (e.key === "ArrowRight") setSplit(Math.min(0.98, split + 0.05)); }} /></>}
                </>}
              {over && <div className="drop over" style={{ position: "absolute", inset: 0 }}><b>Drop to add</b></div>}
            </div>
          )}
          <div className="strip">
            {tool === "batch" ? (
              <><span>{summary.n > 0 ? `${summary.n} done, ${fmtSize(summary.before)} to ${fmtSize(summary.after)}` : `${items.length} pictures`}</span>
                {running && <div style={{ width: 160 }}><Meter value={items.filter((i) => ["done", "failed", "cancelled"].includes(i.status)).length / items.length} /></div>}
                <span className="right"><Btn icon={Trash2} kind="small plain" disabled={running} onClick={() => { setItems([]); setAt(null); }}>Clear list</Btn></span></>
            ) : (
              <><select className="field" style={{ width: 190, height: 26 }} aria-label="Picture" value={at ?? ""} onChange={(e) => setAt(e.target.value)}>{items.map((i) => <option key={i.id} value={i.id}>{i.name}</option>)}</select>
                {busy && !cropping && <><span className="busy" /><span>Working</span></>}
                <span className="right">
                  <Btn icon={Columns2} kind="small plain" aria-pressed={compare} disabled={cropping || !out} onClick={() => setCompare(!compare)}>Compare</Btn>
                  <Btn icon={Minus} kind="small plain" tip="Zoom out" onClick={() => zoomTo(view.z / 1.25)} /><span style={{ width: 44, textAlign: "center", fontVariantNumeric: "tabular-nums" }}>{Math.round(view.z * dpr * 100)}%</span><Btn icon={Plus} kind="small plain" tip="Zoom in" onClick={() => zoomTo(view.z * 1.25)} />
                  <Btn icon={Maximize} kind="small plain" aria-pressed={fit} onClick={() => setFit(true)}>Fit</Btn><Btn kind="small plain" onClick={() => zoomTo(1 / dpr)}>Actual size</Btn>
                </span></>
            )}
          </div>
        </div>

        <aside className="props" aria-label="Settings">
          <div className="inner">
            {tool !== "batch" && info && <section><h3>Original</h3><dl className="dl"><dt>Dimensions</dt><dd>{info.width} × {info.height} px</dd><dt>File size</dt><dd>{fmtSize(info.size)}</dd><dt>Format</dt><dd>{info.format}{info.bit_depth > 8 && `, ${info.bit_depth} bit`}{info.has_alpha && ", transparent"}</dd>{info.dpi && <><dt>Print resolution</dt><dd>{info.dpi} DPI</dd></>}</dl></section>}

            {tool === "resize" && <section><h3>Resize</h3>
              <Label text="Scale"><div style={{ display: "flex", gap: 5, flexWrap: "wrap" }}>{[100, 75, 50, 25].map((p) => <Btn key={p} kind="small" aria-pressed={p === 100 ? !r.resize : r.resize?.mode === "percent" && r.resize.width === p} onClick={() => patch({ resize: p === 100 ? null : { width: p, height: null, mode: "percent", enlarge: false } })}>{p}%</Btn>)}</div></Label>
              <div style={{ height: 10 }} /><Label text="Longest side"><div style={{ display: "flex", gap: 5, flexWrap: "wrap" }}>{[3840, 1920, 1280, 800].map((p) => <Btn key={p} kind="small" aria-pressed={r.resize?.mode === "fit" && r.resize.width === p} onClick={() => patch({ resize: { width: p, height: p, mode: "fit", enlarge: false } })}>{p} px</Btn>)}</div></Label>
              <p className="hint" style={{ marginTop: 8 }}>The shape stays the same and small pictures are not enlarged. For exact numbers, use Dimensions.</p></section>}
            {tool === "dimensions" && <section><h3>Dimensions in pixels</h3>
              <div className="pair" style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>{(["width", "height"] as const).map((k) => <Label key={k} text={k === "width" ? "Width" : "Height"}><input type="number" min={1} max={30000} className="field" value={(r.resize?.mode === "exact" ? r.resize[k] : out?.[k] ?? crop[k]) ?? ""} onChange={(e) => setDims(k, e.target.value)} /></Label>)}</div>
              <div style={{ marginTop: 6 }}><Check checked={lock} onChange={setLock}>Keep the shape</Check></div>
              {!lock && <p className="hint">The picture may look stretched.</p>}
              {r.resize && <Btn kind="small" onClick={() => patch({ resize: null })}>Original dimensions</Btn>}
              <div style={{ height: 10 }} /><Label text="Print resolution (DPI)"><input type="number" min={1} max={2400} className="field" placeholder="Not set" value={r.dpi ?? ""} onChange={(e) => patch({ dpi: e.target.value ? Math.max(1, Math.min(2400, +e.target.value)) : null })} /></Label>
              <p className="hint" style={{ marginTop: 6 }}>{out && r.dpi ? `Prints at ${((out.width / r.dpi) * 2.54).toFixed(1)} × ${((out.height / r.dpi) * 2.54).toFixed(1)} cm. ` : ""}DPI only tells printers how large to print. It is saved in JPG and PNG files.</p></section>}
            {tool === "crop" && <section><h3>Crop</h3>
              <div style={{ display: "flex", gap: 5, flexWrap: "wrap" }}>{([["Free", null], ["1:1", 1], ["4:3", 4 / 3], ["3:2", 1.5], ["16:9", 16 / 9], ["3:4", 0.75], ["9:16", 9 / 16], ["35 × 45", 35 / 45]] as [string, number | null][]).map(([l, v]) => <Btn key={l} kind="small" aria-pressed={ratio === v} onClick={() => setCropRatio(v)}>{l}</Btn>)}</div>
              <dl className="dl" style={{ marginTop: 10 }}><dt>Area</dt><dd>{crop.width} × {crop.height} px</dd></dl>
              {r.crop && <Btn kind="small" style={{ marginTop: 8 }} onClick={() => { patch({ crop: null }); setRatio(null); }}>Remove crop</Btn>}</section>}
            {tool === "rotate" && <section><h3>Rotate</h3><div style={{ display: "flex", gap: 6 }}><Btn icon={RotateCcw} onClick={() => turn(-90)}>Left</Btn><Btn icon={RotateCw} onClick={() => turn(90)}>Right</Btn><Btn onClick={() => turn(180)}>180°</Btn></div></section>}
            {tool === "flip" && <section><h3>Flip</h3><div style={{ display: "flex", gap: 6 }}><Btn icon={FlipHorizontal2} aria-pressed={r.flip_h} onClick={() => patch({ flip_h: !r.flip_h, crop: null })}>Horizontal</Btn><Btn icon={FlipVertical2} aria-pressed={r.flip_v} onClick={() => patch({ flip_v: !r.flip_v, crop: null })}>Vertical</Btn></div></section>}
            {tool === "metadata" && <section><h3>Photo details</h3>
              {info?.has_location && <Note tone="warn">This picture contains the place where it was taken.</Note>}
              <div style={{ margin: "8px 0" }}><Check checked={r.keep_metadata} onChange={(v) => patch({ keep_metadata: v })}>Keep these details in the copy</Check></div>
              {info?.metadata.length ? <dl className="dl selectable">{info.metadata.map(([k, v]: string[], i: number) => <div key={i} style={{ display: "contents" }}><dt>{k}</dt><dd>{v}</dd></div>)}</dl> : <p className="hint">This file has no photo details.</p>}</section>}
            {tool === "batch" && <section><h3>For all pictures</h3><p className="hint">The size limit, format, quality and target below apply to every picture. Crop, rotate and flip apply to single pictures only.</p>
              <div style={{ height: 10 }} /><Label text="Longest side"><select className="field" value={r.resize?.mode === "fit" ? r.resize.width ?? "" : ""} onChange={(e) => patch({ resize: e.target.value ? { width: +e.target.value, height: +e.target.value, mode: "fit", enlarge: false } : null })}><option value="">Keep dimensions</option>{[3840, 2560, 1920, 1280, 800].map((p) => <option key={p} value={p}>{p} px at most</option>)}</select></Label></section>}

            <section><h3>Export</h3><div className="form">
              <Label text="Format"><select className="field" value={r.format ?? ""} onChange={(e) => patch({ format: e.target.value || null })}><option value="">{tool === "batch" ? "Same as the original" : `Same as the original${info ? ` (${info.format})` : ""}`}</option>{FORMATS.map((f) => <option key={f} value={f}>{{ jpg: "JPG", png: "PNG", webp: "WebP", bmp: "BMP", tiff: "TIFF" }[f]}</option>)}</select></Label>
              {fmt === "webp" && <Check checked={r.lossless} onChange={(v) => patch({ lossless: v })}>Lossless</Check>}
              {(lossy || tool === "batch") && <Label text={r.target_bytes ? `Best quality allowed: ${r.quality}` : `Quality: ${r.quality}`}><input type="range" min={5} max={100} style={{ "--part": `${((r.quality - 5) / 95) * 100}%` } as React.CSSProperties} value={r.quality} onChange={(e) => patch({ quality: +e.target.value })} /></Label>}
              {(fmt === "png" || (tool === "batch" && r.format === null)) && <Label text={`PNG compression level: ${r.png_effort} of 5`}><input type="range" min={0} max={5} style={{ "--part": `${r.png_effort * 20}%` } as React.CSSProperties} value={r.png_effort} onChange={(e) => patch({ png_effort: +e.target.value })} /></Label>}
              <Label text="Target file size"><select className="field" value={r.target_bytes == null ? "" : TARGETS.some(([, b]) => b === r.target_bytes) && custom === "" ? r.target_bytes : "custom"} onChange={(e) => { if (e.target.value === "custom") { setCustom("300"); patch({ target_bytes: 300 * 1024 }); } else { setCustom(""); patch({ target_bytes: e.target.value ? +e.target.value : null }); } }}><option value="">No target</option>{TARGETS.map(([l, b]) => <option key={l} value={b}>{l} or less</option>)}<option value="custom">Other size</option></select></Label>
              {custom !== "" && <Label text="Size in KB"><input type="number" min={1} className="field" value={custom} onChange={(e) => { setCustom(e.target.value || "0"); if (+e.target.value > 0) patch({ target_bytes: Math.round(+e.target.value * 1024) }); }} /></Label>}
              {r.target_bytes && <Check checked={r.allow_smaller} onChange={(v) => patch({ allow_smaller: v })}>Allow smaller dimensions if needed</Check>}
            </div></section>
          </div>

          <div className="foot">
            {tool !== "batch" && (error ? <Note tone="bad">{error}</Note> : out && (
              <div style={{ opacity: busy ? 0.55 : 1 }}>
                <div style={{ display: "flex", alignItems: "baseline", gap: 8 }}><span className="big">{fmtSize(out.size)}</span><span className="hint">{saved > 0 ? `${Math.round(saved * 100)}% smaller` : saved < 0 ? `${Math.round(-saved * 100)}% larger` : "same size"}</span>{out.target_met != null && <span style={{ marginLeft: "auto" }}><Tag tone={out.target_met ? "green" : "amber"}>{out.target_met ? "Target met" : "Above target"}</Tag></span>}</div>
                <div className="hint">{out.width} × {out.height} px, {out.format}{out.quality != null && `, quality ${out.quality}`}</div>
                {out.notes.map((n: string) => <div key={n} className="hint" style={{ marginTop: 4 }}>{n}</div>)}
              </div>
            ))}
            <button type="button" className="linkrow" style={{ margin: 0, width: "100%" }} title={dir ?? undefined} onClick={async () => { const d = await pickFolder(); if (d) setDir(d); }}><FileInput size={14} /><span className="main">{dir ? `Save in ${baseName(dir)}` : "Save beside the original"}</span>{dir && <X size={13} onClick={(e) => { e.stopPropagation(); setDir(null); }} />}</button>
            <Label text="Added to the file name"><input className="field" value={suffix} onChange={(e) => setSuffix(e.target.value)} /></Label>
            {tool !== "batch" ? <Btn kind="primary" icon={Save} disabled={!out || busy || !!error} onClick={save}>Save copy</Btn>
              : running ? <div style={{ display: "flex", gap: 6 }}><Btn style={{ flex: 1 }} icon={paused ? Play : Pause} onClick={() => { call("image.pause", { on: !paused }); setPaused(!paused); }}>{paused ? "Continue" : "Pause"}</Btn><Btn style={{ flex: 1 }} icon={X} onClick={() => call("cancel", { job: "images" })}>Cancel</Btn></div>
              : <Btn kind="primary" icon={Save} disabled={!batchable.length} onClick={runBatch}>{batchable.length ? `Save ${batchable.length} cop${batchable.length === 1 ? "y" : "ies"}` : "All done"}</Btn>}
          </div>
        </aside>
      </div>
    </>
  );
}
