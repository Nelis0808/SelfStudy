// Shows all links in a table. It holds no data of its own: everything arrives as
// props, which makes it a "presentational component" (simple to read and reuse).

import { useState } from "react";
import type { Link } from "../types";
import { formatTimestamp, hostOf } from "../utils";

interface Props {
  links: Link[];
  loading: boolean;
  selectedCode: string | null;
  onSelect: (code: string) => void;
  onDelete: (code: string) => void;
}

export function LinkTable({ links, loading, selectedCode, onSelect, onDelete }: Props) {
  const [copiedCode, setCopiedCode] = useState<string | null>(null);

  async function copy(link: Link) {
    try {
      await navigator.clipboard.writeText(link.short_url);
      setCopiedCode(link.code);
      setTimeout(() => setCopiedCode(null), 1500);
    } catch {
      // Clipboard can be blocked (e.g. on plain http): ignore, the link is visible anyway.
    }
  }

  if (links.length === 0) {
    return (
      <p className="card muted">{loading ? "Loading…" : "No links yet. Create your first one above."}</p>
    );
  }

  return (
    <section className="card">
      <h2>Your links</h2>
      <table>
        <thead>
          <tr>
            <th>Short link</th>
            <th>Destination</th>
            <th className="num">Clicks</th>
            <th>Created</th>
            <th aria-label="Actions" />
          </tr>
        </thead>
        <tbody>
          {links.map((link) => (
            <tr key={link.code} className={link.code === selectedCode ? "selected" : undefined}>
              <td>
                <a href={link.short_url} target="_blank" rel="noreferrer">
                  /{link.code}
                </a>
              </td>
              <td className="destination" title={link.target_url}>
                {hostOf(link.target_url)}
              </td>
              <td className="num">{link.click_count}</td>
              <td>{formatTimestamp(link.created_at)}</td>
              <td>
                <div className="actions">
                  <button className="secondary" onClick={() => copy(link)}>
                    {copiedCode === link.code ? "Copied!" : "Copy"}
                  </button>
                  <button className="secondary" onClick={() => onSelect(link.code)}>
                    Stats
                  </button>
                  <button className="danger" onClick={() => onDelete(link.code)}>
                    Delete
                  </button>
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
