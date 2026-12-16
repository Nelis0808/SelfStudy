// The ONLY file that talks to the backend. Components call these functions and
// never use `fetch` directly, so URLs, headers and error handling live in one place.

import type { CreateLinkInput, Link, Stats } from "./types";

// Empty by default: requests go to the same origin ("/api/..."), which the Vite
// dev server (or nginx in Docker) forwards to the Rust backend.
const BASE_URL = import.meta.env.VITE_API_URL ?? "";

/** An error that remembers the HTTP status, so the UI can react to e.g. 401. */
export class ApiError extends Error {
  status: number;

  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

/** Shared helper: sends a request with the API key and turns failures into ApiError. */
async function request<T>(
  path: string,
  apiKey: string,
  options: RequestInit = {},
): Promise<T> {
  const response = await fetch(`${BASE_URL}${path}`, {
    ...options,
    headers: {
      "Content-Type": "application/json",
      "x-api-key": apiKey,
    },
  });

  if (!response.ok) {
    // The backend always answers errors as {"error": "message"}.
    const body = await response.json().catch(() => null);
    throw new ApiError(response.status, body?.error ?? `Request failed (${response.status})`);
  }

  // 204 No Content (delete) has no body to parse.
  if (response.status === 204) {
    return undefined as T;
  }
  return (await response.json()) as T;
}

export const api = {
  listLinks: (apiKey: string) => request<Link[]>("/api/links", apiKey),

  createLink: (apiKey: string, input: CreateLinkInput) =>
    request<Link>("/api/links", apiKey, {
      method: "POST",
      body: JSON.stringify(input),
    }),

  deleteLink: (apiKey: string, code: string) =>
    request<void>(`/api/links/${encodeURIComponent(code)}`, apiKey, {
      method: "DELETE",
    }),

  getStats: (apiKey: string, code: string) =>
    request<Stats>(`/api/links/${encodeURIComponent(code)}/stats`, apiKey),
};
