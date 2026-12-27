export type RenderQueue<P> = { request: (params: P) => void; clear: () => void };

/** Mỗi lúc chỉ vẽ một bản; trong khi chờ chỉ nhớ yêu cầu mới nhất, nên kéo nhanh không bị dồn việc. */
export function createRenderQueue<P, R>(
  render: (params: P) => Promise<R>,
  show: (result: R, params: P) => void,
  fail: (error: unknown) => void,
): RenderQueue<P> {
  let round = 0;
  let running = false;
  let waiting: { params: P } | null = null;

  async function run(params: P) {
    const mine = round;
    running = true;
    try {
      const result = await render(params);
      if (mine === round) show(result, params);
    } catch (error) {
      if (mine === round) fail(error);
    }
    if (mine !== round) return;
    running = false;
    const next = waiting;
    waiting = null;
    if (next) void run(next.params);
  }

  return {
    request(params) {
      if (running) waiting = { params };
      else void run(params);
    },
    /** Đổi sang ảnh khác: bỏ mọi kết quả đang chờ. */
    clear() {
      round += 1;
      running = false;
      waiting = null;
    },
  };
}
