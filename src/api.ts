import { invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type { Params } from "./params";

export { DEFAULTS, isEdited, type Params } from "./params";

export type Failure = { kind: string; message: string };
export type Entry = { path: string; name: string; edited: boolean };
export type Film = { id: string; name: string; description: string };
export type Suggestion = { params: Params; before?: Params; reason: string; wish: string; at: string };
export type Edit = { version: number; params: Params; ai?: Suggestion };
export type Info = {
  width: number;
  height: number;
  camera: string | null;
  lens: string | null;
  taken: string | null;
  edit: Edit | null;
  warning: Failure | null;
};
export type Job = {
  done: number;
  total: number;
  finished: boolean;
  stopped: boolean;
  files: string[];
  errors: { path: string; error: Failure }[];
};

/** Trong app thì gọi Tauri; khi phát triển và chạy e2e test thì gọi dev-server. */
async function call(command: string, args: object): Promise<unknown> {
  if (isTauri()) return invoke("call", { command, args });
  const answer = await fetch(`/api/${command}`, { method: "POST", body: JSON.stringify(args) });
  if (!answer.ok) throw await answer.json();
  return answer.headers.get("Content-Type") === "image/jpeg" ? answer.arrayBuffer() : answer.json();
}

const picture = async (command: string, args: object) =>
  URL.createObjectURL(new Blob([(await call(command, args)) as ArrayBuffer], { type: "image/jpeg" }));

export const api = {
  films: () => call("films", {}) as Promise<Film[]>,
  listFolder: (folder: string) => call("list_folder", { folder }) as Promise<Entry[]>,
  openPhoto: (path: string) => call("open_photo", { path }) as Promise<Info>,
  thumbnail: (path: string) => picture("thumbnail", { path }),
  render: (path: string, params: Params, options: { draft?: boolean; size?: number } = {}) =>
    picture("render", { path, params, ...options }),
  saveEdit: (path: string, edit: Edit) => call("save_edit", { path, edit }) as Promise<null>,
  suggest: (path: string, wish: string, reference: string | null) =>
    call("suggest", { path, wish, reference, consent: true }) as Promise<Suggestion>,
  applyEdit: (paths: string[], params: Params) =>
    call("apply_edit", { paths, params }) as Promise<{ path: string; before?: Params; error?: Failure }[]>,
  exportCancel: (job: number) => call("export_cancel", { job }) as Promise<null>,
  export: (items: { path: string; params?: Params }[], folder: string) =>
    call("export", { items, folder }) as Promise<number>,
  exportStatus: (job: number) => call("export_status", { job }) as Promise<Job>,
};

export function messageOf(error: unknown): string {
  const message = (error as Failure | null)?.message;
  if ((error as Failure | null)?.kind && message) return message;
  console.error(error);
  return "Có lỗi ngoài dự kiến. Thử lại, và nếu vẫn lỗi thì mở lại app.";
}

const query = new URLSearchParams(window.location.search);
export const startFolder = isTauri() ? localStorage.getItem("folder") : query.get("folder");

/** Trả về null khi người dùng bấm Huỷ. */
export async function chooseFolder(title: string, purpose: "photos" | "export"): Promise<string | null> {
  if (isTauri()) return open({ directory: true, title, defaultPath: localStorage.getItem(purpose) ?? undefined });
  return (purpose === "export" && query.get("out")) || window.prompt(title);
}

export async function chooseReference(): Promise<string | null> {
  const title = "Chọn ảnh mẫu";
  if (!isTauri()) return window.prompt(title);
  return open({ title, filters: [{ name: "Ảnh", extensions: ["jpg", "jpeg", "cr2", "JPG", "JPEG", "CR2"] }] });
}

export const fileName = (path: string) => path.slice(path.lastIndexOf("/") + 1);
export const stem = (name: string) => name.replace(/\.[^.]+$/, "");
