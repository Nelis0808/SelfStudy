// Fetches and shows analytics for ONE link: total clicks, a 14-day bar chart
// and the top referrers. The chart is plain HTML + CSS (no chart library), so
// there is nothing hidden: each bar is a <div> whose height is a percentage.

import { useEffect, useState } from "react";
import { api } from "../api";
import type { Stats } from "../types";
import { fillMissingDays, shortDay } from "../utils";

interface Props {
  apiKey: string;
  code: string;
}

const CHART_DAYS = 14;

export function StatsPanel({ apiKey, code }: Props) {
  const [stats, setStats] = useState<Stats | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Load stats when the component appears (the parent re-creates it per link via `key`).
  useEffect(() => {
    let cancelled = false; // guards against setting state after the component is gone

    api
      .getStats(apiKey, code)
      .then((data) => {
        if (!cancelled) setStats(data);
      })
      .catch((e: unknown) => {
        if (!cancelled) setError(e instanceof Error ? e.message : "Could not load stats");
      });

    // The function returned from an effect is its "cleanup", run on unmount.
    return () => {
      cancelled = true;
    };
  }, [apiKey, code]);

  if (error) {
    return (
      <p className="card field-error" role="alert">
        {error}
      </p>
    );
  }
  if (!stats) {
    return <p className="card muted">Loading stats…</p>;
  }

  const days = fillMissingDays(stats.clicks_by_day, CHART_DAYS);
  const maxClicks = Math.max(1, ...days.map((d) => d.clicks)); // avoid dividing by 0

  return (
    <section className="card">
      <h2>
        Stats for /{stats.code} <span className="muted">· {stats.total_clicks} total clicks</span>
      </h2>

      <h3>Last {CHART_DAYS} days</h3>
      <div className="chart" role="img" aria-label={`Clicks per day for the last ${CHART_DAYS} days`}>
        {days.map((d) => (
          <div className="bar-col" key={d.day} title={`${d.day}: ${d.clicks} clicks`}>
            <span className="bar-value">{d.clicks > 0 ? d.clicks : ""}</span>
            <div className="bar" style={{ height: `${(d.clicks / maxClicks) * 100}%` }} />
            <span className="bar-label">{shortDay(d.day)}</span>
          </div>
        ))}
      </div>

      <h3>Top referrers</h3>
      {stats.top_referrers.length === 0 ? (
        <p className="muted">No clicks yet. Open the short link to see data appear.</p>
      ) : (
        <ul className="referrers">
          {stats.top_referrers.map((r) => (
            <li key={r.referrer}>
              <span>{r.referrer}</span>
              <strong>{r.clicks}</strong>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
