import { useEffect, useRef, useState } from "react";
import { chooseReference, fileName, messageOf } from "../api";
import { Button } from "../ui";

const AGREED = "ai-consent";

type Props = {
  /** Tên ảnh đang mở; null khi chưa đọc xong. */
  photo: string | null;
  /** Tên ảnh AI đang chỉnh. */
  asking: string | null;
  error: { text: string; command?: string } | null;
  reason: string | null;
  /** Có khi bước vừa rồi là của AI. */
  onUndo: (() => void) | null;
  /** Ảnh đã chỉnh thì việc chính là xuất, nên nút AI nhường màu đặc. */
  edited: boolean;
  onAsk: (wish: string, reference: string | null) => void;
};

export function AiPanel({ photo, asking, error, reason, onUndo, edited, onAsk }: Props) {
  const [wish, setWish] = useState("");
  const [reference, setReference] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [consenting, setConsenting] = useState(false);
  const ready = photo !== null && asking === null;

  const ask = () => {
    if (!ready) return;
    if (localStorage.getItem(AGREED) !== "yes") return setConsenting(true);
    onAsk(wish, reference);
  };
  const pick = async () => {
    setProblem(null);
    try {
      const chosen = await chooseReference();
      if (chosen) setReference(chosen);
    } catch (error) {
      setProblem(messageOf(error));
    }
  };

  return (
    <section aria-label="AI chỉnh ảnh" className="flex min-w-0 flex-col gap-2">
      <label htmlFor="wish" className="font-semibold">
        Bạn muốn ảnh trông thế nào?
      </label>
      <textarea
        id="wish"
        rows={2}
        maxLength={300}
        value={wish}
        placeholder="Ví dụ: ấm, hoài cổ. Để trống thì AI tự chọn."
        onChange={(event) => setWish(event.target.value)}
        onKeyDown={(event) => {
          // Enter lúc bộ gõ tiếng Việt đang ghép chữ thì chưa phải là gửi.
          if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
          event.preventDefault();
          ask();
        }}
        className="w-full resize-none rounded-md border border-line bg-well px-3 py-2 select-text placeholder:text-quiet hover:border-quiet"
      />
      {reference ? (
        <p className="flex min-w-0 items-center gap-2 text-xs">
          <span className="min-w-0 truncate" title={reference}>
            Ảnh mẫu: {fileName(reference)}
          </span>
          <button type="button" onClick={() => setReference(null)} className="min-h-8 shrink-0 px-1 font-semibold underline hover:text-wax-soft">
            Bỏ
          </button>
        </p>
      ) : (
        <button
          type="button"
          onClick={pick}
          className="min-h-8 self-start text-xs text-quiet underline decoration-line underline-offset-3 hover:text-ink hover:decoration-ink"
        >
          Thêm ảnh mẫu có màu bạn thích
        </button>
      )}
      <Button look={edited ? "ai" : "main"} disabled={!ready} onClick={ask} aria-busy={asking !== null}>
        {asking === null ? (
          "AI chỉnh ảnh"
        ) : (
          <span className="animate-wait truncate">{asking === photo ? "AI đang xem ảnh…" : `AI đang chỉnh ${asking}…`}</span>
        )}
      </Button>
      {(problem ?? error) && (
        <p role="alert" className="wrap-anywhere text-alarm select-text">
          {problem ?? error?.text}
        </p>
      )}
      {!problem && error?.command && <Command key={error.command} text={error.command} />}
      {reason && !error && (
        <p role="status" className="wrap-anywhere select-text">
          {reason}
        </p>
      )}
      {onUndo && (
        <button type="button" onClick={onUndo} className="min-h-8 self-start text-xs font-semibold underline underline-offset-3 hover:text-wax-soft">
          Hoàn tác đề xuất
        </button>
      )}

      {consenting && (
        <Consent
          photo={photo ?? "ảnh"}
          withReference={reference !== null}
          onClose={() => setConsenting(false)}
          onAgree={() => {
            setConsenting(false);
            localStorage.setItem(AGREED, "yes");
            onAsk(wish, reference);
          }}
        />
      )}
    </section>
  );
}

/** Một lệnh để dán vào Terminal. */
function Command({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
    } catch (error) {
      // Vẫn bôi đen và chép tay được.
      console.error(error);
    }
  };
  return (
    <div className="flex min-w-0 items-center gap-2 rounded-md bg-well py-1 pr-1 pl-3">
      <code className="min-w-0 flex-1 text-xs wrap-anywhere select-text">{text}</code>
      <button type="button" onClick={copy} className="min-h-8 shrink-0 rounded px-2 text-xs font-semibold hover:bg-raised">
        {copied ? "Đã chép" : "Sao chép"}
      </button>
    </div>
  );
}

type ConsentProps = { photo: string; withReference: boolean; onClose: () => void; onAgree: () => void };

function Consent({ photo, withReference, onClose, onAgree }: ConsentProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => dialog.current?.showModal(), []);
  return (
    <dialog
      ref={dialog}
      onClose={onClose}
      aria-labelledby="consent-title"
      className="m-auto w-full max-w-md rounded-lg border border-line bg-panel p-6 text-ink backdrop:bg-film/70"
    >
      <h2 id="consent-title" className="text-xl font-bold text-balance">
        Gửi ảnh cho AI?
      </h2>
      <p className="mt-3 text-base wrap-anywhere">
        Một bản thu nhỏ của {photo}
        {withReference && ", ảnh mẫu"} và điều bạn ghi sẽ được gửi tới Claude của Anthropic, qua tài khoản Claude trên máy này.
      </p>
      <p className="mt-2 text-quiet">
        Ngày chụp, máy ảnh và vị trí không được gửi. App chỉ gửi khi bạn bấm “AI chỉnh ảnh”, và chỉ hỏi một lần này.
      </p>
      <div className="mt-6 flex flex-wrap justify-end gap-3">
        <Button onClick={onClose}>Không gửi</Button>
        <Button look="main" onClick={onAgree}>
          Đồng ý và chỉnh
        </Button>
      </div>
    </dialog>
  );
}
