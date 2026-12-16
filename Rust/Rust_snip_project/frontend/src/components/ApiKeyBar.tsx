// A tiny form where you paste the API key. It is kept in the browser's
// localStorage so you don't retype it. (A real product would use user accounts
// and login; see "Limitations" in the README.)

import { useState } from "react";

interface Props {
  apiKey: string;
  onSave: (key: string) => void;
}

export function ApiKeyBar({ apiKey, onSave }: Props) {
  // Local draft: what is typed in the box before pressing Save.
  const [draft, setDraft] = useState(apiKey);

  return (
    <form
      className="key-bar"
      onSubmit={(event) => {
        event.preventDefault(); // stop the browser from reloading the page
        onSave(draft.trim());
      }}
    >
      <label htmlFor="api-key">API key</label>
      <input
        id="api-key"
        type="password"
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        placeholder="x-api-key"
        autoComplete="off"
      />
      <button type="submit">Save</button>
    </form>
  );
}
