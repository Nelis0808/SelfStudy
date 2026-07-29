# Learning FastAPI

Two projects, same spirit as your Flask self-study repo:

## 1. `customer-service-api/`
A progressive learning path: 6 standalone lessons that build up to one
real project — a customer service system storing customer records and
support tickets in SQLite, with API key auth and PII-masking for public
vs staff views. Start here.

## 2. `showcase-project/`
A single live dashboard ("Fleet") built to make FastAPI's biggest
differentiators from Flask *visible* in one sitting: async concurrency
(watch an 8x speedup happen live), automatic validation, and WebSockets.
Look at this once you've done a couple of the lessons and want to see
why people reach for FastAPI specifically.

## Recommended order

1. `customer-service-api/lessons/01` through `03` — the fundamentals
2. `showcase-project/` — see the payoff: what FastAPI can do that took
   real extra work in Flask
3. Back to `customer-service-api/lessons/04` through `06` — SQLite, and
   protecting personal data
4. `customer-service-api/app/` — how it all looks as a real, structured
   project

## Running things locally

Both projects use a virtualenv + `uvicorn`:

```bash
cd customer-service-api   # or showcase-project
python -m venv venv
source venv/bin/activate
pip install -r requirements.txt
uvicorn app.main:app --reload    # customer-service-api
uvicorn main:app --reload        # showcase-project
```

Then open `http://127.0.0.1:8000/docs` for interactive API docs, generated
automatically from your code — no separate documentation to maintain.
