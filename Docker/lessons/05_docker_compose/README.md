# Lesson 5 — Docker Compose

## The problem

`docker run` with lots of flags (volumes, ports, env vars, networks)
gets unwieldy fast — and most real apps need MORE than one container:
your app plus a database, plus maybe a cache. Manually starting each
one, in the right order, on a shared network, by hand, doesn't scale.

## The fix: describe it declaratively

`docker-compose.yml` lets you write down the whole setup — every
service, how they're built, how they connect — and start all of it
with one command.

## Look at `docker-compose.yml` in this folder

```yaml
services:
  app:
    build: ./app
    depends_on:
      - redis

  redis:
    image: redis:7-alpine
    volumes:
      - redis-data:/data

volumes:
  redis-data:
```

- `services:` — one entry per container you want running.
- `app: build: ./app` — build this service from the Dockerfile in
  `./app` (instead of `image:`, which pulls a pre-built image like
  `redis` does below).
- `depends_on: [redis]` — start `redis` before `app` (note: this only
  controls *start order*, not "wait until redis is actually ready" —
  that's why `app.py` has its own retry loop).
- `redis: image: redis:7-alpine` — use the official Redis image
  directly, no Dockerfile needed since we're not customizing it.
- `volumes: - redis-data:/data` — a **named volume**: Docker manages
  where this lives, and it persists even if the `redis` container is
  removed and recreated.

## The key thing Compose gives you for free: networking

Look at `app/app.py` — it connects to Redis using the hostname
`"redis"`, not `localhost` or an IP address. Compose automatically
creates a private network for all services in the file, and each
service can reach the others **by service name**. You never hardcode
an IP.

## TRY THIS

```bash
cd 05_docker_compose
docker compose up --build
```

Watch the output — you'll see logs from BOTH `app` and `redis`,
prefixed by service name. The `app` container should print a visit
count.

```bash
# Run it again (Ctrl+C first to stop, or in a new terminal):
docker compose up
```

The visit count keeps climbing across restarts — that's the named
volume keeping Redis's data alive independent of the container's
lifecycle.

```bash
# Tear everything down, including the volume (fresh start):
docker compose down -v
```

## Useful Compose commands

| Command | What it does |
|---|---|
| `docker compose up` | Start everything (build first if needed with `--build`) |
| `docker compose up -d` | Same, but detached (runs in background) |
| `docker compose down` | Stop and remove containers + network |
| `docker compose down -v` | ...and also delete named volumes |
| `docker compose logs -f app` | Follow logs for just the `app` service |
| `docker compose ps` | List this project's running services |

**NEXT:** `06_multi_stage_builds` — shrinking your final image by
throwing away tools you only needed during the build.
