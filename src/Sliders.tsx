import { useId, useRef } from "react";
import type { Marks } from "./ai-marks";
import { useGlide } from "./ai/glide";
import type { Params } from "./params";

type Key = Exclude<keyof Params, "film">;
type Row = { key: Key; name: string; help: string; min: number; max: number; step?: number };

const both = { min: -100, max: 100 };
const STRENGTH: Row = { key: "strength", name: "Cường độ", help: "Kéo về trái để màu phim nhẹ đi.", min: 0, max: 100 };
const BASIC: Row[] = [
  { key: "exposure", name: "Sáng", help: "Làm cả ảnh sáng lên hoặc tối đi.", min: -3, max: 3, step: 0.05 },
  { key: "temperature", name: "Ấm / lạnh", help: "Phải thì ngả vàng, trái thì ngả xanh.", ...both },
];
const ADVANCED: Row[] = [
  { key: "contrast", name: "Tương phản", help: "Phải thì sáng tối tách rõ, trái thì ảnh dịu.", ...both },
  { key: "highlights", name: "Vùng sáng", help: "Kéo về trái để cứu trời và chỗ bị chói.", ...both },
  { key: "shadows", name: "Vùng tối", help: "Kéo về phải để thấy rõ chi tiết trong bóng.", ...both },
  { key: "tint", name: "Xanh lá / hồng", help: "Sửa ảnh bị ám màu, như dưới đèn tuýp.", ...both },
  { key: "saturation", name: "Độ đậm màu", help: "Phải thì màu rực, trái hết cỡ thì đen trắng.", ...both },
  { key: "grain", name: "Hạt phim", help: "Thêm hạt mịn như ảnh chụp bằng phim.", min: 0, max: 100 },
];

type Props = {
  params: Params;
  marks: Marks;
  /** Đổi mỗi khi AI vừa chỉnh ảnh đang mở. */
  glide: number;
  disabled: boolean;
  /** `sameMove`: vẫn đang trong cùng một lần kéo. */
  onChange: (part: Partial<Params>, sameMove: boolean) => void;
};

export function Sliders({ params, marks, glide, disabled, onChange }: Props) {
  const moving = useRef<Key | null>(null);
  const row = (row: Row, off = false) => (
    <Slider
      key={row.key}
      row={row}
      value={params[row.key]}
      was={marks[row.key]}
      glide={glide}
      disabled={disabled || off}
      onChange={(value) => {
        const same = moving.current === row.key;
        moving.current = row.key;
        onChange({ [row.key]: value }, same);
      }}
      onDone={() => (moving.current = null)}
    />
  );
  const changed = ADVANCED.filter(({ key }) => params[key] !== 0).length;
  const byAi = ADVANCED.filter(({ key }) => marks[key] !== undefined).length;

  return (
    <div className="flex flex-col gap-5">
      {row(STRENGTH, params.film === "none")}
      {BASIC.map((r) => row(r))}
      <details className="group">
        <summary className="flex min-h-10 list-none items-center gap-2 rounded font-semibold hover:text-wax-soft [&::-webkit-details-marker]:hidden">
          <svg viewBox="0 0 16 16" aria-hidden className="size-4 fill-none stroke-current stroke-2 transition-transform group-open:rotate-90">
            <path d="M6 3l5 5-5 5" strokeLinecap="round" strokeLinejoin="round" />
          </svg>
          Nâng cao
          {byAi > 0 ? (
            <span className="ml-auto text-xs text-wax">AI đã chỉnh {byAi} thanh</span>
          ) : (
            changed > 0 && <span className="ml-auto text-xs font-normal text-quiet">đã chỉnh {changed}</span>
          )}
        </summary>
        <div className="flex flex-col gap-5 pt-3">{ADVANCED.map((r) => row(r))}</div>
      </details>
    </div>
  );
}

function Slider({
  row,
  value,
  was,
  glide,
  disabled,
  onChange,
  onDone,
}: {
  row: Row;
  value: number;
  /** Vị trí trước khi AI kéo; không có nếu AI không kéo thanh này. */
  was: number | undefined;
  glide: number;
  disabled: boolean;
  onChange: (value: number) => void;
  onDone: () => void;
}) {
  const id = useId();
  const seen = useGlide(value, glide);
  const byAi = was !== undefined;
  return (
    <div>
      <div className="flex justify-between font-semibold">
        <label htmlFor={id}>{row.name}</label>
        <output htmlFor={id} className="tabular-nums">
          {written(row, seen)}
        </output>
      </div>
      <div className="relative mt-1">
        {byAi && (
          <WaxStroke from={(was - row.min) / (row.max - row.min)} to={(seen - row.min) / (row.max - row.min)} />
        )}
        <input
        id={id}
        type="range"
        min={row.min}
        max={row.max}
        step={row.step ?? 1}
        value={seen}
        disabled={disabled}
        aria-describedby={`${id}-help`}
        title="Bấm đúp để về mặc định"
        onChange={(event) => onChange(event.target.valueAsNumber)}
        onDoubleClick={() => {
          onDone();
          onChange(row.key === "strength" ? 100 : 0);
          onDone();
        }}
        onPointerUp={onDone}
        onKeyUp={onDone}
        onBlur={onDone}
        className={`relative block w-full ${byAi ? "[&::-webkit-slider-thumb]:bg-wax" : ""}`}
        />
      </div>
      <p id={`${id}-help`} className="text-xs text-quiet">
        {row.help}
        {byAi && <span className="text-wax"> AI đã kéo từ {written(row, was)}.</span>}
      </p>
    </div>
  );
}

/** Nét bút sáp từ chỗ cũ tới chỗ AI kéo; vạch chéo là chỗ cũ. Vị trí tính theo 0..1 của thanh. */
function WaxStroke({ from, to }: { from: number; to: number }) {
  const at = (part: number) => `calc(9px + (100% - 18px) * ${part})`;
  const line = "absolute fill-none stroke-wax";
  return (
    <>
      <svg
        viewBox="0 0 100 10"
        preserveAspectRatio="none"
        aria-hidden
        className={`${line} top-1.5 h-3`}
        style={{ left: at(Math.min(from, to)), width: `calc((100% - 18px) * ${Math.abs(to - from)})` }}
      >
        <path d="M0 6C18 3 34 7.5 52 5S84 3.5 100 5.5" strokeWidth={5} strokeLinecap="round" vectorEffect="non-scaling-stroke" />
      </svg>
      <svg viewBox="0 0 10 20" aria-hidden className={`${line} top-0.5 h-5 w-2.5 -translate-x-1/2`} style={{ left: at(from) }}>
        <path d="M6.5 2C5.5 7 5 12 3.5 18" strokeWidth={2.5} strokeLinecap="round" />
      </svg>
    </>
  );
}

function written({ key, min }: Row, value: number): string {
  const text = key === "exposure" ? value.toFixed(2).replace(".", ",") : String(Math.round(value));
  return min < 0 && value > 0 ? `+${text}` : text.replace("-", "−");
}
