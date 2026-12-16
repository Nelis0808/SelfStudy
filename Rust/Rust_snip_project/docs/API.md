# API reference

Base URL: `http://localhost:3000`. All bodies are JSON.

**Authentication.** Everything under `/api` needs the header `x-api-key: <API_KEY>`.
`GET /{code}` (the redirect) and `GET /health` are public.

**Errors** always look like this, with a matching HTTP status:

```json
{ "error": "that short code is already taken" }
```

| Status | Meaning | Example cause |
|---|---|---|
| 401 | Unauthorized | missing or wrong `x-api-key` |
| 404 | Not found | unknown code |
| 409 | Conflict | `custom_code` already used |
| 422 | Unprocessable | invalid URL or code |
| 429 | Too many requests | rate limit exceeded |
| 500 | Server error | database failure (details are logged, never sent to the client) |

---

## `GET /health`
Public. Checks the server and the database.

```json
{ "status": "ok" }
```

## `GET /{code}`
Public. Records a click and redirects with **307 Temporary Redirect** to the target URL.
Returns 404 if the code does not exist.

```
HTTP/1.1 307 Temporary Redirect
location: https://github.com/rust-lang/rust
```

## `POST /api/links`
Create a short link.

| Field | Type | Required | Rules |
|---|---|---|---|
| `url` | string | yes | valid `http` or `https` URL, max 2048 characters |
| `custom_code` | string | no | 3-32 characters: letters, digits, `-`, `_`. Not reserved (`api`, `health`, ...). If omitted, a random 7-character code is generated. |

```bash
curl -X POST localhost:3000/api/links \
  -H "x-api-key: $KEY" -H "content-type: application/json" \
  -d '{"url": "https://react.dev/learn", "custom_code": "react-docs"}'
```

**201 Created**

```json
{
  "code": "react-docs",
  "short_url": "http://localhost:3000/react-docs",
  "target_url": "https://react.dev/learn",
  "created_at": "2026-12-15 10:25:53",
  "click_count": 0
}
```

`created_at` is UTC.

## `GET /api/links`
All links, newest first, each with its `click_count`. Returns an array of the object above.

## `GET /api/links/{code}`
One link, or 404.

## `DELETE /api/links/{code}`
**204 No Content** on success (the link and all its clicks are deleted), or 404.

## `GET /api/links/{code}/stats`
Analytics for one link.

```json
{
  "code": "rust",
  "total_clicks": 16,
  "clicks_by_day": [{ "day": "2026-12-15", "clicks": 16 }],
  "top_referrers": [
    { "referrer": "https://news.ycombinator.com/", "clicks": 7 },
    { "referrer": "(direct)", "clicks": 6 },
    { "referrer": "https://www.linkedin.com/", "clicks": 3 }
  ]
}
```

- `clicks_by_day`: last 14 days, UTC, **only days that had clicks** (the frontend fills in zeros).
- `top_referrers`: up to 5. `(direct)` means no `Referer` header was sent.
