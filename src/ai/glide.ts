import { useEffect, useRef, useState } from "react";

const TIME = 500;

/** Khi `signal` đổi, giá trị chạy dần tới chỗ mới để người xem thấy AI kéo thanh nào. */
export function useGlide(value: number, signal: number): number {
  const [moving, setMoving] = useState<number | null>(null);
  const last = useRef({ value, signal });

  useEffect(() => {
    const from = last.current;
    last.current = { value, signal };
    if (from.signal === signal || from.value === value) return setMoving(null);
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let frame = 0;
    const begin = performance.now();
    const move = (now: number) => {
      const left = Math.max(0, 1 - (now - begin) / TIME) ** 3;
      setMoving(left > 0 ? value + (from.value - value) * left : null);
      if (left > 0) frame = requestAnimationFrame(move);
    };
    move(begin);
    return () => cancelAnimationFrame(frame);
  }, [value, signal]);

  return moving ?? value;
}
