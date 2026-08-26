# Lesson 4 — Volumes & Bind Mounts

## The problem

By default, a container's filesystem is sealed off from your machine.
That's great for isolation, but annoying while developing: edit
`app.py`, and the running container still has the OLD copy baked in
from when the image was built. You'd need to rebuild after every save.

## The fix: bind mount your code in

A **bind mount** maps a folder on your machine directly into the
container, live. Not a copy — the same files. Edit locally, the
container sees it instantly, no rebuild.

```bash
docker run --rm -v "$(pwd)":/app volumes-demo
```

`-v "$(pwd)":/app` means: "whatever's in my current folder on the host
IS `/app` inside the container." The `COPY app.py .` in the Dockerfile
still runs at build time (so the image works standalone too), but the
bind mount at `docker run` time overrides it with your live files.

## TRY THIS

```bash
cd 04_volumes_bind_mounts
docker build -t volumes-demo .

# Run WITHOUT the mount first — this uses whatever was baked into the image:
docker run --rm volumes-demo

# Now edit app.py — change the printed message.

# Run again WITHOUT the mount:
docker run --rm volumes-demo
# ^ still prints the OLD message. The image is frozen; you didn't rebuild.

# Now run WITH the bind mount:
docker run --rm -v "$(pwd)":/app volumes-demo
# ^ prints your NEW message — it's reading the live file from disk.

# Edit app.py again, no rebuild, run the exact same command:
docker run --rm -v "$(pwd)":/app volumes-demo
# ^ picks up the new edit instantly.
```

## Volumes vs. bind mounts (the actual distinction)

- **Bind mount** — maps a specific folder from your host machine. What
  we just did. Best for "I want my source code live inside the
  container while I develop."
- **Named volume** — Docker manages the storage location itself
  (you don't pick a host path). Best for data that should *outlive*
  the container but doesn't need to be human-browsable on the host —
  e.g. a database's data directory.

For everyday app development, bind mounts (what this lesson covers)
are what you'll reach for constantly. Named volumes come up once
you're running something stateful like a database in Lesson 5.

**NEXT:** `05_docker_compose` — instead of remembering long `docker
run` commands with flags like this, describe the whole setup in one
file and start it with one command.
