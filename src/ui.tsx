import type { ButtonHTMLAttributes, ReactNode } from "react";

const BUTTON =
  "inline-flex min-h-10 items-center justify-center gap-2 rounded-md px-4 font-semibold transition-colors duration-150 disabled:cursor-not-allowed";
const LOOKS = {
  main: "bg-wax text-on-wax hover:bg-wax-soft active:bg-wax disabled:bg-raised disabled:text-quiet",
  ai: "border-2 border-wax text-wax hover:bg-wax hover:text-on-wax active:bg-wax-soft disabled:border-line disabled:bg-transparent disabled:text-quiet",
  plain:
    "border border-line text-ink hover:border-ink hover:bg-raised active:bg-tray disabled:border-raised disabled:bg-transparent disabled:text-line",
};

export function Button({
  look = "plain",
  className = "",
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & { look?: keyof typeof LOOKS }) {
  return <button type="button" className={`${BUTTON} ${LOOKS[look]} ${className}`} {...rest} />;
}

/** Vòng bút sáp quanh thứ đang được chọn. */
export function WaxCircle() {
  return (
    <svg
      viewBox="0 0 108 100"
      preserveAspectRatio="none"
      aria-hidden
      className="pointer-events-none absolute -inset-x-1.5 -inset-y-2 h-[calc(100%+16px)] w-[calc(100%+12px)] fill-none stroke-wax"
    >
      <path
        d="M20 12C60 0 104 14 102 48S66 100 34 92 0 60 8 34 40 6 74 10"
        pathLength={1}
        strokeDasharray={1}
        strokeWidth={4}
        strokeLinecap="round"
        vectorEffect="non-scaling-stroke"
        className="animate-draw [stroke-dasharray:1]"
      />
    </svg>
  );
}

/** Một thông báo thay cho ảnh: lần đầu mở, thư mục trống, hoặc lỗi. */
export function Notice({ title, body, alert, children }: { title: string; body: string; alert?: boolean; children?: ReactNode }) {
  return (
    <div role={alert ? "alert" : undefined} className="m-auto flex w-full max-w-md min-w-0 flex-col items-start gap-3 p-8">
      <h2 className="max-w-full text-2xl font-bold text-balance wrap-anywhere">{title}</h2>
      <p className="text-base text-quiet">{body}</p>
      <div className="mt-3 flex flex-wrap gap-3">{children}</div>
    </div>
  );
}
