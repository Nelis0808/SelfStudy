# Lesson 1 — Hello Docker

## The problem Docker solves

"It works on my machine" — your app needs a specific Python version,
specific libraries, maybe specific system tools. Docker packages the app
*and* everything it needs into one unit that runs identically on any
machine that has Docker installed.

## Three words you need to keep straight

- **Dockerfile** — a text recipe: "start from Python, copy in my code,
  install these packages, run this command." You write this once.
- **Image** — the actual thing built from that recipe. A frozen,
  read-only snapshot: a filesystem plus instructions. You *build* this.
- **Container** — a running instance of an image. You can start, stop,
  and delete containers; the image underneath stays untouched. One
  image → many containers, just like one class → many objects if
  you've done any OOP.

Analogy: Dockerfile = recipe, Image = the baked cake, Container = a
slice being eaten. You can bake many cakes from one recipe, and cut
many slices from one cake.

## Look at `Dockerfile` in this folder

```dockerfile
FROM python:3.12-slim

WORKDIR /app

COPY app.py .

CMD ["python", "app.py"]
```

Line by line:
- `FROM python:3.12-slim` — start from an existing image someone already
  built (official, minimal Python 3.12). You almost never start "from
  nothing."
- `WORKDIR /app` — every instruction after this runs inside `/app`
  inside the container (Docker creates the folder if it's missing).
- `COPY app.py .` — copy `app.py` from your machine into `/app` inside
  the image.
- `CMD [...]` — the command that runs when a container starts from this
  image. Not run during the build — only when you `docker run`.

## TRY THIS

```bash
# from inside this lesson's folder:
docker build -t hello-docker .
docker run hello-world_typo   # <- watch this fail, that's expected
docker run hello-docker
```

You should see the app's output print to your terminal. That output
came from a process running inside an isolated container — not your
host Python, even if you don't have Python installed at all.

Now run it again:

```bash
docker run hello-docker
```

Same output, but this is a **completely new container**, created fresh
from the same image. Nothing about the first run affected this one —
that isolation is the whole point.

**NEXT:** `02_images_vs_containers` — the commands you'll actually use
day-to-day to manage images and containers.
