import { memo, useEffect, useRef, useState } from "react";
import { stem, type Entry } from "./api";
import { thumbnail } from "./thumbs";
import { WaxCircle } from "./ui";

type Props = {
  photos: Entry[];
  current: string | null;
  /** Các ảnh được chọn; null khi không ở chế độ chọn nhiều. */
  picked: Set<string> | null;
  onClick: (path: string, event: { shiftKey: boolean; metaKey: boolean }) => void;
  /** Mở ảnh cách ảnh hiện tại `step` ảnh. */
  onMove: (step: number) => void;
  /** Đổi khi người dùng bấm thử lại ảnh đang mở. */
  attempt: number;
};

export function Filmstrip({ photos, current, picked, onClick, onMove, attempt }: Props) {
  return (
    <div
      role="listbox"
      onKeyDown={(event) => {
        if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
        event.preventDefault();
        const columns = getComputedStyle(event.currentTarget).gridTemplateColumns.split(" ").length;
        onMove(event.key === "ArrowDown" ? columns : -columns);
      }}
      aria-label="Ảnh trong thư mục"
      aria-multiselectable={picked !== null}
      className="grid min-h-0 flex-1 auto-rows-max grid-cols-1 gap-x-3 gap-y-3 overflow-y-auto px-4 pt-2 pb-6 xl:grid-cols-2"
    >
      {photos.map((photo) => (
        <Frame key={photo.path} photo={photo} open={photo.path === current} picked={picked && picked.has(photo.path)} onClick={onClick} attempt={photo.path === current ? attempt : 0} />
      ))}
    </div>
  );
}

const Frame = memo(function Frame({
  photo,
  open,
  picked,
  onClick,
  attempt,
}: {
  photo: Entry;
  open: boolean;
  picked: boolean | null;
  onClick: Props["onClick"];
  attempt: number;
}) {
  const box = useRef<HTMLButtonElement>(null);
  const [picture, setPicture] = useState<string | "broken" | null>(null);

  useEffect(() => {
    let gone = false;
    const seen = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return;
      seen.disconnect();
      thumbnail(photo.path).then(
        (url) => gone || setPicture(url),
        () => gone || setPicture("broken"),
      );
    });
    seen.observe(box.current!);
    return () => {
      gone = true;
      seen.disconnect();
    };
  }, [photo.path, attempt]);

  useEffect(() => {
    if (!open) return;
    box.current?.scrollIntoView({ block: "nearest" });
    // Đang dùng bàn phím trong dải ảnh thì con trỏ bàn phím đi theo ảnh đang mở.
    if (box.current?.parentElement?.contains(document.activeElement)) box.current.focus({ preventScroll: true });
  }, [open]);

  return (
    <button
      ref={box}
      type="button"
      role="option"
      aria-selected={picked ?? open}
      aria-current={open}
      tabIndex={open || picked !== null ? 0 : -1}
      title={photo.name}
      onClick={(event) => onClick(photo.path, event)}
      className="group min-w-0 scroll-my-6 text-left"
    >
      <span className="relative block aspect-square">
        {picture === "broken" ? (
          <span className="flex h-full items-center justify-center bg-well p-2 text-center text-xs text-quiet">
            Không đọc được
          </span>
        ) : picture ? (
          <img src={picture} alt="" draggable={false} className="h-full w-full object-contain transition-opacity group-hover:opacity-85" />
        ) : (
          <span className="block h-full animate-wait bg-well" />
        )}
        {open && <WaxCircle />}
        {picked !== null && (
          <span
            aria-hidden
            className={`absolute top-1 right-1 flex size-6 items-center justify-center rounded border-2 ${picked ? "border-wax bg-wax" : "border-ink bg-film/70"}`}
          >
            {picked && (
              <svg viewBox="0 0 16 16" className="size-4 fill-none stroke-on-wax stroke-[2.5]">
                <path d="M3 8.5l3.5 3.5L13 4.5" strokeLinecap="round" strokeLinejoin="round" />
              </svg>
            )}
          </span>
        )}
      </span>
      <span className={`mt-1.5 block truncate text-xs ${open ? "font-semibold text-wax" : "text-quiet"}`}>
        {stem(photo.name)}
      </span>
    </button>
  );
});
