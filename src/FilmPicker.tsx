import { useEffect, useState } from "react";
import { api, DEFAULTS, type Film } from "./api";

const PLAIN: Film = { id: "none", name: "Không phim", description: "Màu gốc của máy ảnh" };

type Props = { films: Film[]; path: string; value: string; onChange: (film: string) => void };

/** Mỗi màu phim được cho xem trên chính ảnh đang mở. */
export function FilmPicker({ films, path, value, onChange }: Props) {
  const [samples, setSamples] = useState<Record<string, string>>({});
  const all = [PLAIN, ...films];

  useEffect(() => {
    let gone = false;
    const made: string[] = [];
    setSamples({});
    void (async () => {
      for (const film of [PLAIN, ...films]) {
        // Thiếu một ảnh mẫu thì vẫn chọn được màu đó bằng tên.
        const url = await api.render(path, { ...DEFAULTS, film: film.id }, { draft: true, size: 240 }).catch(() => null);
        if (gone) {
          if (url) URL.revokeObjectURL(url);
          return;
        }
        if (!url) continue;
        made.push(url);
        setSamples((before) => ({ ...before, [film.id]: url }));
      }
    })();
    return () => {
      gone = true;
      made.forEach((url) => URL.revokeObjectURL(url));
    };
  }, [path, films]);

  return (
    <fieldset className="shrink-0 bg-tray px-4 py-3">
      <legend className="sr-only">Màu phim</legend>
      <div className="mx-auto grid max-w-5xl grid-cols-5 gap-2 lg:grid-cols-10">
        {all.map((film) => (
          <label key={film.id} title={film.description} className="group relative min-w-0 text-center">
            <input
              type="radio"
              name="film"
              value={film.id}
              checked={film.id === value}
              onChange={() => onChange(film.id)}
              className="peer absolute inset-0 z-10 h-full w-full cursor-pointer appearance-none opacity-0"
            />
            <span className="block aspect-[3/2] overflow-hidden bg-well outline-wax peer-checked:outline-3 peer-focus-visible:outline-2 peer-focus-visible:outline-offset-4 peer-focus-visible:outline-ink group-hover:opacity-85 max-lg:aspect-[2/1]">
              {samples[film.id] ? (
                <img src={samples[film.id]} alt="" draggable={false} className="h-full w-full object-cover" />
              ) : (
                <span className="block h-full animate-wait bg-raised" />
              )}
            </span>
            <span className="mt-1.5 line-clamp-2 text-xs leading-tight text-quiet peer-checked:font-semibold peer-checked:text-wax">
              {film.name}
            </span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}
