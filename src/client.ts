// Client for the example API.
export interface Options {
  baseUrl: string;
  timeoutMs: number;
  retries: number;
}

export const defaults: Options = {
  baseUrl: "https://example.com/api",
  timeoutMs: 10_000,
  retries: 3,
};

export function endpoint(options: Options, path: string): string {
  return new URL(path, options.baseUrl).toString();
}

export function banner(name: string): string {
  return `Client ${name}
ready`;
}

export async function fetchJson(url: string, options: Options): Promise<unknown> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), options.timeoutMs);
  try {
    const response = await fetch(url, { signal: controller.signal, headers: { accept: "application/json" } });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    return await response.json();
  } finally {
    clearTimeout(timer);
  }
}

export function backoff(attempt: number): number {
  return Math.min(100 * 2 ** attempt, 10_000);
}

export function describe(options: Options): string {
  return `${options.baseUrl} with ${options.retries} retries and ${options.timeoutMs} ms`;
}
