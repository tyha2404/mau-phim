import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  api,
  chooseFolder,
  DEFAULTS,
  fileName,
  isEdited,
  messageOf,
  startFolder,
  stem,
  type Entry,
  type Failure,
  type Film,
  type Info,
  type Params,
  type Suggestion,
} from "./api";
import { marks } from "./ai-marks";
import { AiPanel } from "./ai/AiPanel";
import { FilmPicker } from "./FilmPicker";
import { Filmstrip } from "./Filmstrip";
import { change as step, redo, start, undo, type History } from "./history";
import { createRenderQueue } from "./render-queue";
import { createSaver } from "./saver";
import { Sliders } from "./Sliders";
import { Button, Notice } from "./ui";

type Shown = { edited: string | null; original: string | null };
/** `more`: phần không thành công, bên cạnh phần đã xong. */
type Said = { text: string; bad: boolean; more?: string } | null;
/** Đề xuất của AI cho một ảnh, và các thông số ngay trước khi nó được áp. */
type Asked = { suggestion: Suggestion; before: Params | null };
const NOTHING: Shown = { edited: null, original: null };

export function App() {
  const [folder, setFolder] = useState(startFolder);
  const [photos, setPhotos] = useState<Entry[] | null>(null);
  const [folderError, setFolderError] = useState<string | null>(null);
  const [films, setFilms] = useState<Film[]>([]);
  const [current, setCurrent] = useState<string | null>(null);
  const [info, setInfo] = useState<Info | null>(null);
  const [photoError, setPhotoError] = useState<string | null>(null);
  const [edits, setEdits] = useState<Record<string, History<Params>>>({});
  /** Ảnh chưa lưu được bản chỉnh, và lý do. */
  const [unsaved, setUnsaved] = useState<Record<string, { text: string; retry: boolean }>>({});
  const [shown, setShown] = useState<Shown>(NOTHING);
  const [comparing, setComparing] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const [photoAttempt, setPhotoAttempt] = useState(0);
  const [exporting, setExporting] = useState<{ job: number | null; done: number; total: number; stopping: boolean } | null>(null);
  const [applying, setApplying] = useState(false);
  const [picked, setPicked] = useState<Set<string> | null>(null);
  const lastPicked = useRef<string | null>(null);
  const [said, setSaid] = useState<Said>(null);

  const params = (current && edits[current]?.now) || DEFAULTS;
  const [asked, setAsked] = useState<Record<string, Asked>>({});
  const askedNow = useRef(asked);
  const remember = useCallback((path: string, found: Asked) => {
    askedNow.current = { ...askedNow.current, [path]: found };
    setAsked(askedNow.current);
  }, []);
  const [asking, setAsking] = useState<string | null>(null);
  const [aiError, setAiError] = useState<{ path: string; kind?: string; text: string } | null>(null);
  const [glide, setGlide] = useState(0);
  /** Ảnh đang hiện trên màn hình, sau khi đã đọc xong. */
  const onScreen = useRef<string | null>(null);
  onScreen.current = info && current;
  /** Ảnh có bản chỉnh của app mới hơn: không được ghi đè. */
  const locked = useRef(new Set<string>());
  const editsNow = useRef(edits);
  editsNow.current = edits;

  // Thư mục
  useEffect(() => {
    let gone = false;
    setPhotos(null);
    setFolderError(null);
    setCurrent(null);
    setPicked(null);
    if (!folder) return;
    Promise.all([api.listFolder(folder), api.films()]).then(
      ([found, all]) => {
        if (gone) return;
        setFilms(all);
        setPhotos(found);
        setCurrent(found[0]?.path ?? null);
      },
      (error) => gone || setFolderError(messageOf(error)),
    );
    return () => {
      gone = true;
    };
  }, [folder, attempt]);

  const pickFolder = useCallback(async () => {
    try {
      const chosen = await chooseFolder("Chọn thư mục ảnh", "photos");
      if (!chosen) return;
      localStorage.setItem("folder", chosen);
      localStorage.setItem("photos", chosen);
      setSaid(null);
      setFolder(chosen);
      setAttempt((n) => n + 1);
    } catch (error) {
      setSaid({ text: messageOf(error), bad: true });
    }
  }, []);

  // Ảnh đang mở
  const queue = useMemo(
    () =>
      createRenderQueue(
        (job: { path: string; params: Params; draft: boolean }) => api.render(job.path, job.params, { draft: job.draft }),
        (url) =>
          setShown((before) => {
            if (before.edited && before.edited !== before.original) URL.revokeObjectURL(before.edited);
            return { ...before, edited: url };
          }),
        (error) => setSaid({ text: messageOf(error), bad: true }),
      ),
    [],
  );

  const saver = useMemo(
    () =>
      createSaver(api.saveEdit, (path, error) =>
        setUnsaved(({ [path]: _, ...others }) =>
          error ? { ...others, [path]: { text: whyNotSaved(error), retry: true } } : others,
        ),
      ),
    [],
  );

  useEffect(() => {
    if (!isTauri()) return;
    // Tauri đợi hàm này xong rồi mới đóng cửa sổ, nên lần chỉnh cuối không bị mất.
    const stop = getCurrentWindow().onCloseRequested(() => saver.flush());
    return () => void stop.then((off) => off());
  }, [saver]);

  useEffect(() => {
    let gone = false;
    const made: string[] = [];
    const draw = async (params: Params) => {
      const url = await api.render(current!, params);
      made.push(url);
      return url;
    };
    queue.clear();
    setInfo(null);
    setPhotoError(null);
    setComparing(false);
    if (!current) return;
    void (async () => {
      try {
        const opened = await api.openPhoto(current);
        if (gone) return;
        const history = editsNow.current[current] ?? start({ ...DEFAULTS, ...opened.edit?.params });
        const first = await draw(history.now);
        if (gone) return;
        const saved = opened.edit?.ai;
        if (saved && !askedNow.current[current]) remember(current, { suggestion: saved, before: saved.before ?? null });
        if (opened.warning) {
          locked.current.add(current);
          const text = opened.warning.message;
          setUnsaved((before) => ({ ...before, [current]: { text, retry: false } }));
        }
        const plain = !isEdited(history.now);
        // AI có thể vừa trả lời cho ảnh này trong lúc ảnh đang được đọc.
        const latest = editsNow.current[current] ?? history;
        editsNow.current = { ...editsNow.current, [current]: latest };
        setEdits(editsNow.current);
        setInfo(opened);
        setShown({ edited: first, original: plain ? first : null });
        if (latest !== history) queue.request({ path: current, params: latest.now, draft: false });
        if (plain) return;
        const original = await draw(DEFAULTS);
        if (!gone) setShown((before) => ({ ...before, original }));
      } catch (error) {
        if (!gone) setPhotoError(messageOf(error));
      }
    })();
    return () => {
      gone = true;
      made.forEach((url) => URL.revokeObjectURL(url));
      setShown(NOTHING);
      void saver.flush();
    };
  }, [current, photoAttempt, queue, saver, remember]);

  const settle = useRef(0);
  const applyTo = useCallback(
    (path: string, move: (history: History<Params>) => History<Params>, dragging = false) => {
      const before = editsNow.current[path];
      if (!before) return;
      const history = move(before);
      if (history === before) return;
      editsNow.current = { ...editsNow.current, [path]: history };
      setEdits(editsNow.current);
      if (!locked.current.has(path)) {
        saver.queue(path, { version: 1, params: history.now, ai: askedNow.current[path]?.suggestion });
      }
      if (onScreen.current !== path) return;
      window.clearTimeout(settle.current);
      const draw = (draft: boolean) => queue.request({ path, params: history.now, draft });
      if (!dragging) return draw(false);
      draw(true);
      // Dừng tay thì thay bản nháp bằng bản chính xác.
      settle.current = window.setTimeout(() => draw(false), 180);
    },
    [queue, saver],
  );
  const apply = useCallback(
    (move: (history: History<Params>) => History<Params>, dragging = false) => {
      if (onScreen.current) applyTo(onScreen.current, move, dragging);
    },
    [applyTo],
  );

  const askBusy = useRef(false);
  const ask = async (wish: string, reference: string | null) => {
    const path = onScreen.current;
    if (askBusy.current || !path) return;
    askBusy.current = true;
    setAsking(path);
    setAiError(null);
    try {
      const suggestion = await api.suggest(path, wish, reference);
      const before = editsNow.current[path]?.now;
      if (!before) return;
      remember(path, { suggestion: { ...suggestion, before }, before });
      if (onScreen.current === path) setGlide((n) => n + 1);
      // Thêm một bước, kể cả khi trùng thông số cũ, để hoàn tác luôn bỏ đúng đề xuất này.
      applyTo(path, (h) => step(h, suggestion.params));
    } catch (error) {
      setAiError({ path, kind: (error as Failure | null)?.kind, text: messageOf(error) });
    } finally {
      askBusy.current = false;
      setAsking(null);
    }
  };

  useEffect(() => () => window.clearTimeout(settle.current), [current]);

  const move = useCallback(
    (by: number) => {
      const at = (photos ?? []).findIndex((photo) => photo.path === current);
      const next = photos?.[at + by];
      if (next) setCurrent(next.path);
    },
    [photos, current],
  );

  // Bàn phím: trái/phải đổi ảnh, giữ \ để xem ảnh gốc
  useEffect(() => {
    const down = (event: KeyboardEvent) => {
      // Đang gõ chữ thì các phím này là của ô chữ.
      if (event.target instanceof HTMLTextAreaElement || document.querySelector("dialog[open]")) return;
      if (event.metaKey && event.key.toLowerCase() === "z") {
        event.preventDefault();
        return apply(event.shiftKey ? redo : undo);
      }
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      if (event.key === "\\") return setComparing(true);
      const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
      if (!step || !photos || event.target instanceof HTMLInputElement) return;
      move(step);
    };
    const up = (event: KeyboardEvent) => event.key === "\\" && setComparing(false);
    const stop = () => setComparing(false);
    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", stop);
    window.addEventListener("pointerup", stop);
    return () => {
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
      window.removeEventListener("blur", stop);
      window.removeEventListener("pointerup", stop);
    };
  }, [photos, move, apply]);

  // Chọn nhiều ảnh. ⌘-bấm và ⇧-bấm dùng được ngay, không cần bấm nút trước.
  const pickPhoto = useCallback(
    (path: string, { shiftKey, metaKey }: { shiftKey: boolean; metaKey: boolean }) => {
      if (!picked && !shiftKey && !metaKey) return setCurrent(path);
      const next = new Set(picked ?? (current ? [current] : []));
      const paths = (photos ?? []).map((photo) => photo.path);
      const from = paths.indexOf(lastPicked.current ?? current ?? path);
      if (shiftKey && from >= 0) {
        const to = paths.indexOf(path);
        paths.slice(Math.min(from, to), Math.max(from, to) + 1).forEach((each) => next.add(each));
      } else if (!next.delete(path)) next.add(path);
      lastPicked.current = path;
      setPicked(next);
    },
    [picked, current, photos],
  );
  const startPicking = () => {
    lastPicked.current = current;
    setSaid(null);
    setPicked(new Set(current ? [current] : []));
  };

  const busy = useRef(false);
  const others = [...(picked ?? [])].filter((path) => path !== current);
  const applyToPicked = async () => {
    if (busy.current || others.length === 0) return;
    busy.current = true;
    setApplying(true);
    setSaid(null);
    try {
      // Ghi nốt những gì đang chờ, để bản cũ không đè lên bản vừa áp.
      await saver.flush();
      const results = await api.applyEdit(others, params);
      for (const { path, before, error } of results) {
        if (!before || (error && error.kind !== "read_only")) continue;
        const known = editsNow.current[path] ?? start({ ...DEFAULTS, ...before });
        editsNow.current = { ...editsNow.current, [path]: step(known, params) };
      }
      setEdits(editsNow.current);
      const failed = results.filter((result) => result.error);
      const ok = results.length - failed.length;
      setSaid({
        text: [ok > 0 && `Đã áp cho ${ok} ảnh.`, listOf("Chưa lưu được", failed)].filter(Boolean).join(" "),
        bad: failed.length > 0,
      });
    } catch (error) {
      setSaid({ text: messageOf(error), bad: true });
    } finally {
      busy.current = false;
      setApplying(false);
    }
  };

  const exportPhotos = async (paths: string[]) => {
    if (busy.current || paths.length === 0) return;
    busy.current = true;
    setExporting({ job: null, done: 0, total: paths.length, stopping: false });
    setSaid(null);
    try {
      const out = await chooseFolder("Chọn nơi lưu ảnh", "export");
      if (!out) return;
      localStorage.setItem("export", out);
      // Ảnh chưa mở trong phiên này thì phần lõi tự đọc bản chỉnh đã lưu.
      const job = await api.export(
        paths.map((path) => ({ path, params: editsNow.current[path]?.now })),
        out,
      );
      let status = await api.exportStatus(job);
      while (!status.finished) {
        const { done, total, stopped } = status;
        setExporting({ job, done, total, stopping: stopped });
        await new Promise((next) => setTimeout(next, 200));
        status = await api.exportStatus(job);
      }
      const { files, errors, stopped } = status;
      const made = files.length === 1 && paths.length === 1 ? fileName(files[0]) : `${files.length} ảnh`;
      const summary = stopped ? `Đã dừng, xuất được ${files.length} ảnh.` : files.length > 0 && `Đã xuất ${made}`;
      const failed = paths.length === 1 ? errors[0]?.error.message : listOf("Không xuất được", errors);
      setSaid({ text: summary || failed || "", bad: !summary, more: summary ? failed : undefined });
    } catch (error) {
      setSaid({ text: messageOf(error), bad: true });
    } finally {
      busy.current = false;
      setExporting(null);
    }
  };
  const stopExport = async () => {
    if (!exporting?.job) return;
    setExporting({ ...exporting, stopping: true });
    try {
      await api.exportCancel(exporting.job);
    } catch (error) {
      setSaid({ text: messageOf(error), bad: true });
    }
  };

  if (!folder)
    return (
      <main className="flex h-full bg-table">
        <Notice
          title="Mở một thư mục ảnh"
          body="Chọn thư mục có ảnh CR2 hoặc JPEG từ máy ảnh. Màu Phim không bao giờ sửa ảnh gốc của bạn."
        >
          <Button look="main" onClick={pickFolder}>
            Chọn thư mục ảnh
          </Button>
          {said && <Message said={said} />}
        </Notice>
      </main>
    );

  const history = current ? edits[current] : undefined;
  // Ảnh đang mở trước, rồi tới ảnh khác còn chưa lưu được.
  const troubles = Object.entries(unsaved);
  const notSaved = troubles.find(([path]) => path === current) ?? troubles.find(([, { retry }]) => retry);
  const edited = isEdited(params);
  const film = films.find((f) => f.id === params.film);
  const picture = (comparing && shown.original) || shown.edited;
  const name = current ? fileName(current) : "";
  const found = current ? asked[current] : undefined;
  const byAi = found?.before ? marks(found.before, found.suggestion.params, params) : {};
  const aiFilm = found && found.suggestion.params.film === params.film && found.before?.film !== params.film;
  const aiShows = Object.keys(byAi).length > 0 || aiFilm;

  return (
    <div className="grid h-full grid-cols-[132px_minmax(0,1fr)_264px] xl:grid-cols-[232px_minmax(0,1fr)_330px]">
      <nav className="flex min-h-0 min-w-0 flex-col bg-film">
        <div className="px-4 pt-4 pb-3">
          <h1 className="text-xl font-bold tracking-tight xl:text-2xl">Màu Phim</h1>
          <button
            type="button"
            onClick={pickFolder}
            title={folder}
            className="block min-h-8 max-w-full truncate text-left text-xs text-quiet underline decoration-line underline-offset-3 hover:text-ink hover:decoration-ink"
          >
            {fileName(folder) || folder}
          </button>
        </div>
        {photos ? (
          <>
            {photos.length > 1 && (
              <button
                type="button"
                onClick={picked ? () => setPicked(null) : startPicking}
                className="mx-4 mb-2 min-h-8 self-start text-left text-xs font-semibold hover:text-wax-soft"
              >
                {picked ? "Thôi chọn" : "Chọn nhiều ảnh"}
              </button>
            )}
            <Filmstrip photos={photos} current={current} picked={picked} onClick={pickPhoto} onMove={move} attempt={photoAttempt} />
          </>
        ) : (
          !folderError && <p className="animate-wait px-4 text-xs text-quiet">Đang tìm ảnh…</p>
        )}
      </nav>

      <main className="flex min-h-0 min-w-0 flex-col bg-table">
        <div className="relative flex min-h-0 flex-1 p-4 xl:p-6">
          {folderError ? (
            <Notice alert title="Không mở được thư mục" body={folderError}>
              <Button look="main" onClick={() => setAttempt((n) => n + 1)}>
                Thử lại
              </Button>
              <Button onClick={pickFolder}>Chọn thư mục khác</Button>
            </Notice>
          ) : photos?.length === 0 ? (
            <Notice
              title="Chưa có ảnh nào"
              body="Thư mục này chưa có ảnh CR2 hoặc JPEG. Chép ảnh từ thẻ nhớ vào đây, hoặc mở thư mục khác."
            >
              <Button look="main" onClick={pickFolder}>
                Chọn thư mục khác
              </Button>
              <Button onClick={() => setAttempt((n) => n + 1)}>Tìm lại</Button>
            </Notice>
          ) : photoError ? (
            <Notice alert title={stem(name)} body={photoError}>
              <Button onClick={() => setPhotoAttempt((n) => n + 1)}>Thử lại</Button>
            </Notice>
          ) : picture ? (
            <>
              <img
                src={picture}
                alt="Ảnh đang chỉnh"
                draggable={false}
                className="absolute inset-4 m-auto max-h-[calc(100%-2rem)] max-w-[calc(100%-2rem)] xl:inset-6 xl:max-h-[calc(100%-3rem)] xl:max-w-[calc(100%-3rem)]"
              />
              {comparing && (
                <p className="absolute top-6 left-1/2 -translate-x-1/2 rounded bg-film px-3 py-1 text-xs font-semibold">Ảnh gốc</p>
              )}
            </>
          ) : (
            <p className="m-auto animate-wait text-base text-quiet">Đang đọc ảnh…</p>
          )}
        </div>
        {info && current && (
          <FilmPicker films={films} path={current} value={params.film} onChange={(film) => apply((h) => step(h, { ...h.now, film }))} />
        )}
      </main>

      <aside className="flex min-h-0 min-w-0 flex-col bg-panel">
        <div className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto p-4 xl:p-6">
          <AiPanel
            photo={info ? stem(name) : null}
            asking={asking && stem(fileName(asking))}
            error={
              aiError && {
                text: aiError.path === current ? aiError.text : `${short(aiError.path)}: ${aiError.text}`,
                command: COMMANDS[aiError.kind ?? ""],
              }
            }
            edited={edited || picked !== null}
            onUndo={found && params === found.suggestion.params && history?.past.length ? () => apply(undo) : null}
            reason={(aiShows && found?.suggestion.reason) || null}
            onAsk={ask}
          />
          <div className="min-w-0">
            <h2 className="text-xl font-bold xl:text-2xl">{film?.name ?? "Không phim"}</h2>
            <p className="mt-1 text-quiet">{film?.description ?? "Chọn một màu phim ở dưới ảnh để bắt đầu."}</p>
          </div>
          <Sliders
            key={current}
            params={params}
            marks={byAi}
            glide={glide}
            disabled={!info}
            onChange={(part, sameMove) => apply((h) => step(h, { ...h.now, ...part }, sameMove), true)}
          />
          {info && (
            <p className="mt-auto min-w-0 pt-2 text-xs wrap-anywhere text-quiet">
              <span className="line-clamp-2 font-semibold text-ink">{name}</span>
              {[info.camera, info.lens, `${info.width} × ${info.height}`].filter(Boolean).join(" · ")}
            </p>
          )}
        </div>
        <div className="grid shrink-0 grid-cols-2 gap-2 border-t border-raised p-4 xl:px-6">
          <div className="col-span-2 flex max-h-36 flex-col gap-2 overflow-y-auto empty:hidden">
            {notSaved && (
              <div>
                <Message
                  said={{ text: notSaved[0] === current ? notSaved[1].text : `${short(notSaved[0])}: ${notSaved[1].text}`, bad: true }}
                />
                {notSaved[1].retry && (
                  <button type="button" onClick={() => saver.flush()} className="min-h-8 font-semibold underline underline-offset-3 hover:text-wax-soft">
                    Lưu lại
                  </button>
                )}
              </div>
            )}
            {said && <Message said={said} />}
          </div>
          {exporting?.job ? (
            <Progress {...exporting} onStop={stopExport} />
          ) : picked ? (
            <>
              <p className="col-span-2 font-semibold">Đã chọn {picked.size} ảnh</p>
              <Button className="col-span-2" disabled={!info || applying || others.length === 0} onClick={applyToPicked}>
                {applying ? "Đang áp…" : `Áp kiểu này cho ${others.length} ảnh`}
              </Button>
              <Button
                look="main"
                className="col-span-2"
                disabled={exporting !== null || applying || picked.size === 0}
                onClick={() => exportPhotos((photos ?? []).map((p) => p.path).filter((path) => picked.has(path)))}
              >
                {`Xuất ${picked.size} ảnh`}
              </Button>
            </>
          ) : (
            <>
          <Button disabled={!history?.past.length} onClick={() => apply(undo)} title="⌘Z">
            Hoàn tác
          </Button>
          <Button disabled={!edited} onClick={() => apply((h) => step(h, DEFAULTS))}>
            Đặt lại
          </Button>
          <Button
            className="col-span-2"
            disabled={!info || !edited}
            onPointerDown={() => setComparing(true)}
            onKeyDown={(event) => event.key === " " && setComparing(true)}
            onKeyUp={() => setComparing(false)}
            title="Giữ để xem, hoặc giữ phím \"
          >
            Giữ xem ảnh gốc
          </Button>
              <Button
                look={edited ? "main" : "plain"}
                className="col-span-2"
                disabled={!info || exporting !== null}
                onClick={() => current && exportPhotos([current])}
              >
                {exporting ? "Đang xuất…" : "Xuất ảnh"}
              </Button>
            </>
          )}
        </div>
      </aside>
    </div>
  );
}

function whyNotSaved(error: unknown): string {
  const kind = (error as Failure | null)?.kind;
  if (kind === "read_only")
    return "Chưa lưu được bản chỉnh: thư mục ảnh đang bị khoá ghi. Bạn vẫn chỉnh tiếp và xuất ra chỗ khác được.";
  return `Chưa lưu được bản chỉnh. ${messageOf(error)}`;
}

/** Lệnh giúp người dùng tự xử lý lỗi AI. */
const COMMANDS: Record<string, string | undefined> = {
  ai_missing: "curl -fsSL https://claude.ai/install.sh | bash",
  ai_login: "claude",
};

/** Tên ảnh cho một câu thông báo: tên quá dài thì giữ đầu và cuối. */
function short(path: string): string {
  const name = stem(fileName(path));
  return name.length > 28 ? `${name.slice(0, 16)}…${name.slice(-8)}` : name;
}

/** "Không xuất được IMG_4: lý do." Nhiều ảnh thì nêu vài tên đầu. */
function listOf(what: string, failed: { path: string; error?: Failure }[]): string | undefined {
  if (failed.length === 0) return undefined;
  const names = failed.slice(0, 3).map(({ path }) => short(path));
  const rest = failed.length > names.length ? ` và ${failed.length - names.length} ảnh khác` : "";
  return `${what} ${names.join(", ")}${rest}. ${failed[0].error?.message ?? ""}`.trim();
}

function Progress({ done, total, stopping, onStop }: { done: number; total: number; stopping: boolean; onStop: () => void }) {
  return (
    <>
      <p className="col-span-2 font-semibold tabular-nums">
        {stopping ? "Đang dừng, chờ xong ảnh này…" : `Đang xuất ${Math.min(done + 1, total)}/${total}`}
      </p>
      <div
        role="progressbar"
        aria-label="Đang xuất ảnh"
        aria-valuemin={0}
        aria-valuemax={total}
        aria-valuenow={done}
        className="col-span-2 h-1.5 overflow-hidden rounded-full bg-raised"
      >
        <div className="h-full origin-left bg-wax transition-transform duration-200" style={{ transform: `scaleX(${done / total})` }} />
      </div>
      <Button className="col-span-2" disabled={stopping} onClick={onStop}>
        Dừng
      </Button>
    </>
  );
}

function Message({ said }: { said: NonNullable<Said> }) {
  return (
    <>
      <p role={said.bad ? "alert" : "status"} className={`wrap-anywhere ${said.bad ? "text-alarm" : "text-ink"}`}>
        {said.text}
      </p>
      {said.more && (
        <p role="alert" className="wrap-anywhere text-alarm">
          {said.more}
        </p>
      )}
    </>
  );
}
