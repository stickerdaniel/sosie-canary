export interface Options {
  baseUrl: string;
  timeoutMs: number;
  retries: number;
}

export const defaults: Options = {
  baseUrl: "https://example.com/api",
  timeoutMs: 5000,
  retries: 2,
};

export function endpoint(options: Options, path: string): string {
  return `${options.baseUrl}/${path}`;
}

export function banner(name: string): string {
  return "Client " + name;
}

export async function fetchJson(url: string, options: Options): Promise<unknown> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), options.timeoutMs);
  try {
    const response = await fetch(url, { signal: controller.signal });
    return await response.json();
  } finally {
    clearTimeout(timer);
  }
}

export function backoff(attempt: number): number {
  return 100 * 2 ** attempt;
}

export function describe(options: Options): string {
  return `${options.baseUrl} with ${options.retries} retries`;
}
