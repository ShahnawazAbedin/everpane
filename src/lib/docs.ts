// What can be done with a stored document, from every place that shows one.
import { call, change, picture, pickFolder, toast, type Row } from "./core";

export const HAS_PICTURE = ["pdf", "jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"];

export async function openDoc(id: string) {
  const r = await change("docs.open", { id });
  if (r?.shown) toast("Everpane does not start programs. This one is shown in Explorer instead.");
}
export const copyDocs = (ids: string[]) => change("docs.copy", { ids }, ids.length > 1 ? `${ids.length} documents copied. Paste them with Ctrl+V.` : "Copied. Paste it into an email, a chat or a folder with Ctrl+V.");
export async function copyPath(path: string) {
  try { await navigator.clipboard.writeText(path); toast("Location copied. Paste it as the file name when a website asks for a file.", "good"); } catch { toast("The clipboard is not available right now.", "bad"); }
}
export async function saveDocs(ids: string[] | null) {
  const dir = await pickFolder();
  if (!dir) return;
  const r = await change("docs.save", { ids, dir });
  if (r) toast(`${r.count} ${r.count === 1 ? "copy" : "copies"} saved${r.missing ? `, ${r.missing} missing` : ""}`, r.missing ? "bad" : "good", { label: "Show in folder", run: () => change("reveal", { path: r.path }) });
}
export async function trashDocs(ids: string[]) {
  if (await change("state", { ids, action: "trash" })) toast(ids.length > 1 ? `${ids.length} documents moved to trash` : "Moved to trash", "good", { label: "Undo", run: () => change("state", { ids, action: "restore" }) });
}

// ---- small pictures: at most four at a time, and the last 300 are remembered ----
const kept = new Map<string, string>();
const queue: (() => void)[] = [];
let busy = 0;
const next = () => { while (busy < 4 && queue.length) { busy++; queue.shift()!(); } };
/** Returns the picture, or null if there is none. `still` says whether it is still needed. */
export function thumb(r: Row, still: () => boolean): Promise<string | null> {
  const key = `${r.id}:${r.fs_modified_at}`, known = kept.get(key);
  if (known) return Promise.resolve(known);
  return new Promise((resolve) => {
    queue.push(async () => {
      let url: string | null = kept.get(key) ?? null;
      try {
        if (!url && still()) {
          url = await picture(`document:${r.id}`, 320);
          kept.set(key, url);
          if (kept.size > 300) { const [old, u] = kept.entries().next().value!; kept.delete(old); URL.revokeObjectURL(u); }
        }
      } catch { /* The file type is shown instead. */ }
      busy--;
      resolve(url);
      next();
    });
    next();
  });
}
export const newFolder = async (name: string, parent: string | null) => call<Row>("docs.folder", { action: "create", name, parent_id: parent });
