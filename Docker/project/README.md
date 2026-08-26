# Project — Containerize `customer-service-api`

This takes the real FastAPI project already in this repo
(`FastAPI/customer-service-api`) and wraps it in Docker, using
everything from the lessons folder:

- A `Dockerfile` (lesson 1) that installs dependencies before copying
  code, in the right order (lesson 3).
- A `docker-compose.yml` (lesson 5) with a bind mount (lesson 4) so you
  can keep editing the FastAPI code you already wrote and see changes
  live, without rebuilding.

## Setup

This folder (`Docker/project/`) must sit alongside `FastAPI/` in the
repo root — the paths in `docker-compose.yml` are written relative to
that layout:

```
SelfStudy/
├── Docker/
│   └── project/
│       ├── Dockerfile
│       └── docker-compose.yml   <- you are running commands from here
└── FastAPI/
    └── customer-service-api/
        └── app/
```

No separate `pip install` needed — Docker handles that inside the
image, using the `requirements.txt` that's already in
`customer-service-api/`.

## TRY THIS

```bash
cd Docker/project
docker compose up --build
```

Open **http://localhost:8000/docs** — same Swagger UI you'd get
running `uvicorn app.main:app --reload` locally, except now it's
running inside a container, with no Python or dependencies installed
on your actual machine.

Try the same flow from the FastAPI README:

1. Click **Authorize**, enter `staff-secret-key-123`
2. `POST /customers` — create a customer
3. `GET /customers/{id}/public` — no auth, phone masked, email absent
4. `POST /customers/{id}/tickets` — open a support ticket

## Now prove the bind mount works

With `docker compose up` still running, open
`FastAPI/customer-service-api/app/main.py` on your machine and change
the `"hint"` string in the `root()` function. Save it.

You did NOT run `docker build` again. Refresh **http://localhost:8000/**
in your browser — the change is already there. `--reload` (in the
`command:` override in `docker-compose.yml`) makes uvicorn restart
itself automatically whenever it notices a file change inside the
container — and thanks to the bind mount, your saved edit already
showed up inside the container the instant you hit save.

## What's different from running it locally

Nothing, functionally — that's the point. Anyone who clones this repo
and has Docker installed can run this exact project with one command,
without installing Python 3.x specifically, without creating a
virtualenv, without any version mismatches. The Dockerfile IS the
setup instructions, just executable instead of written in a README.

## Where to go from here

- Add a proper `.dockerignore` (skip `__pycache__`, `.venv`, the
  `.db` file if you don't want a stale one baked into images you
  build without the compose bind mount).
- Try lesson 6's multi-stage pattern here once `requirements.txt`
  grows to include anything that needs compiling.
- Swap SQLite for a real Postgres service in `docker-compose.yml`
  (same pattern as the `redis` service in lesson 5) — this is the
  natural next step once you outgrow a single-file database.
