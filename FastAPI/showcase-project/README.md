# Fleet — a FastAPI showcase

A single dashboard that makes FastAPI's three biggest advantages over
Flask **visible**, not just explained:

1. **Async concurrency** — `/fetch-sync` vs `/fetch-async` hit the same 8
   simulated weather stations (each ~0.5s). Sync takes ~4.0s; async takes
   ~0.5s. Same server, same work, ~8× faster because the requests run
   concurrently instead of queueing.
2. **Automatic validation** — `POST /stations` is guarded by a Pydantic
   model with real constraints. Submit something invalid in the dashboard
   or in `/docs` and watch FastAPI reject it field-by-field, with zero
   validation code written by hand.
3. **WebSockets** — `/ws/live` streams each station's result to the
   browser the instant it's ready, instead of waiting for the whole batch.
   This is built into FastAPI/Starlette directly — no extra library needed
   (Flask needs `Flask-SocketIO` or similar bolted on).

## Run it locally

```bash
cd showcase-project
python -m venv venv
source venv/bin/activate      # Windows: venv\Scripts\activate
pip install -r requirements.txt
uvicorn main:app --reload
```

Open **http://127.0.0.1:8000** for the dashboard, or **http://127.0.0.1:8000/docs**
for the interactive API docs.

## What to try

- Click **"Run the race"** — watch the sync bar crawl to ~4s while the
  async bar finishes in ~0.5s, for identical work.
- Break the validation form on purpose: latitude `999`, longitude `-400`,
  a 1-character name. Watch field-specific errors appear instantly.
- Click **"Start live feed"** — station cards light up one at a time, out
  of order, as each simulated station "reports in" over the WebSocket.

## Why this matters (the short version)

Flask is synchronous by default: one request blocks the worker until it's
done, so I/O-heavy work (calling other APIs, hitting slow databases,
handling many concurrent users) needs extra tooling (gevent, Celery, etc.)
to scale. FastAPI is built on `async`/`await` from the ground up, so this
kind of concurrency is just... how you write the function. That's the gap
`/fetch-sync` vs `/fetch-async` makes visible in about a second and a half
of watching two bars race.
