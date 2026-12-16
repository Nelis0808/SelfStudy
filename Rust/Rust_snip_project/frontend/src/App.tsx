// The root component. It owns the app's state (API key, list of links, which
// link is selected) and passes data DOWN to child components as props.
// Children tell the parent about events by calling functions it passes down
// (e.g. `onCreated`). This "state lives in the parent" pattern is the core of React.

import { useCallback, useEffect, useState } from "react";
import { api, ApiError } from "./api";
import { ApiKeyBar } from "./components/ApiKeyBar";
import { CreateLinkForm } from "./components/CreateLinkForm";
import { LinkTable } from "./components/LinkTable";
import { StatsPanel } from "./components/StatsPanel";
import type { Link } from "./types";

const STORAGE_KEY = "snip-api-key";

export default function App() {
  // useState returns [currentValue, functionToChangeIt]. Changing it re-renders.
  const [apiKey, setApiKey] = useState(() => localStorage.getItem(STORAGE_KEY) ?? "");
  const [links, setLinks] = useState<Link[]>([]);
  const [selectedCode, setSelectedCode] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  // Fetch the list from the backend. `useCallback` keeps the same function
  // between renders unless `apiKey` changes, which `useEffect` below relies on.
  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      setLinks(await api.listLinks(apiKey));
      setError(null);
    } catch (e) {
      setLinks([]);
      setError(
        e instanceof ApiError && e.status === 401
          ? "The API key was rejected. Check it matches API_KEY in the backend."
          : e instanceof Error
            ? e.message
            : "Something went wrong",
      );
    } finally {
      setLoading(false);
    }
  }, [apiKey]);

  // useEffect runs code AFTER rendering, whenever the listed values change.
  // Here: load the links when the page opens and whenever the key changes.
  useEffect(() => {
    if (apiKey) {
      void refresh();
    }
  }, [apiKey, refresh]);

  function handleSaveKey(newKey: string) {
    localStorage.setItem(STORAGE_KEY, newKey);
    setApiKey(newKey);
  }

  async function handleDelete(code: string) {
    if (!window.confirm(`Delete /${code} and all its click data?`)) {
      return;
    }
    try {
      await api.deleteLink(apiKey, code);
      if (selectedCode === code) {
        setSelectedCode(null);
      }
      await refresh();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Could not delete the link");
    }
  }

  return (
    <main className="app">
      <header className="header">
        <h1>
          Snip <span className="tagline">short links with click analytics</span>
        </h1>
        <ApiKeyBar apiKey={apiKey} onSave={handleSaveKey} />
      </header>

      {error && (
        <p className="banner banner-error" role="alert">
          {error}
        </p>
      )}

      {!apiKey ? (
        <p className="card muted">Enter your API key above to get started.</p>
      ) : (
        <>
          <CreateLinkForm
            apiKey={apiKey}
            onCreated={(link) => {
              setSelectedCode(link.code);
              void refresh();
            }}
          />
          <LinkTable
            links={links}
            loading={loading}
            selectedCode={selectedCode}
            onSelect={setSelectedCode}
            onDelete={handleDelete}
          />
          {selectedCode && (
            // `key` makes React start a fresh StatsPanel when the selection changes.
            <StatsPanel key={selectedCode} apiKey={apiKey} code={selectedCode} />
          )}
        </>
      )}
    </main>
  );
}
