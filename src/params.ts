export type Params = {
  film: string;
  strength: number;
  exposure: number;
  contrast: number;
  highlights: number;
  shadows: number;
  temperature: number;
  tint: number;
  saturation: number;
  grain: number;
};

export const DEFAULTS: Params = {
  film: "none",
  strength: 100,
  exposure: 0,
  contrast: 0,
  highlights: 0,
  shadows: 0,
  temperature: 0,
  tint: 0,
  saturation: 0,
  grain: 0,
};

export const isEdited = (params: Params) =>
  (Object.keys(DEFAULTS) as (keyof Params)[]).some((key) => key !== "strength" && params[key] !== DEFAULTS[key]);
