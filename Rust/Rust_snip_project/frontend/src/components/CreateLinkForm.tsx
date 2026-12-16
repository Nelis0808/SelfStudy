// The form that creates a link. This is a "controlled form": React state is the
// single source of truth for what is typed in each input.

import { useState, type FormEvent } from "react";
import { api } from "../api";
import type { Link } from "../types";

interface Props {
  apiKey: string;
  onCreated: (link: Link) => void; // parent decides what happens next
}

export function CreateLinkForm({ apiKey, onCreated }: Props) {
  const [url, setUrl] = useState("");
  const [customCode, setCustomCode] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    setSubmitting(true);
    setError(null);

    try {
      const link = await api.createLink(apiKey, {
        url,
        // Send custom_code only if the user typed one.
        custom_code: customCode.trim() || undefined,
      });
      setUrl("");
      setCustomCode("");
      onCreated(link);
    } catch (e) {
      // Show the backend's validation message, e.g. "that short code is already taken".
      setError(e instanceof Error ? e.message : "Could not create the link");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <form className="card form" onSubmit={handleSubmit}>
      <h2>Create a short link</h2>
      <div className="form-row">
        <input
          type="url"
          required
          value={url}
          onChange={(event) => setUrl(event.target.value)}
          placeholder="https://example.com/a/very/long/address"
          aria-label="Long URL"
        />
        <input
          value={customCode}
          onChange={(event) => setCustomCode(event.target.value)}
          placeholder="custom-code (optional)"
          aria-label="Custom code"
          maxLength={32}
        />
        <button type="submit" disabled={submitting}>
          {submitting ? "Creating…" : "Shorten"}
        </button>
      </div>
      {error && (
        <p className="field-error" role="alert">
          {error}
        </p>
      )}
    </form>
  );
}
