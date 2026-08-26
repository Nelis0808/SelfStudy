# Lesson 3 — Dockerfile Layers & Caching

This is the single most useful thing to understand about writing
Dockerfiles well. Get this wrong and every build takes minutes; get it
right and most builds take seconds.

## The idea

Docker builds an image one instruction at a time, and **caches the
result of each instruction as a "layer."** On the next build, if an
instruction's inputs haven't changed, Docker reuses the cached layer
instead of re-running it — and it does this top to bottom, so as soon
as ONE instruction's inputs change, every instruction after it must
re-run too, even if they individually look unchanged.

That means **instruction order is a performance decision**, not just
style. Put things that change rarely (installing dependencies) before
things that change constantly (your actual code).

## Look at `Dockerfile` in this folder

```dockerfile
FROM python:3.12-slim
WORKDIR /app

# Copy ONLY the dependency list first...
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# ...THEN copy the actual code.
COPY app.py .

CMD ["python", "app.py"]
```

If this were reversed — `COPY . .` before `pip install` — then editing
a single comment in `app.py` would invalidate the cache for `pip
install` too, meaning Docker reinstalls every dependency from scratch,
every single time you save a file. On a real project with 30+
dependencies, that's the difference between a 2-second rebuild and a
2-minute one.

## TRY THIS — watch the cache in action

```bash
cd 03_dockerfile_layers_caching

# 1. First build — everything runs, nothing cached yet
docker build -t layers-demo .
# Watch the output: every line says something like "[3/5] RUN pip install..."

# 2. Build again with NO changes
docker build -t layers-demo .
# Notice: every step says "CACHED". Near-instant.

# 3. Now edit app.py — change the printed message to anything else.
#    Then build again:
docker build -t layers-demo .
# Notice: the requirements.txt / pip install steps are STILL cached
# (they say CACHED), but the COPY app.py step and everything after it
# re-runs. Because only app.py changed, only the layers built FROM
# app.py onward were invalidated.

# 4. Now edit requirements.txt instead (add a blank line, save).
docker build -t layers-demo .
# This time pip install re-runs too — because ITS input changed.
```

## The general rule

Order your Dockerfile from **least likely to change** to **most likely
to change**:

1. Base image (`FROM`)
2. System-level setup (rarely changes)
3. Dependency files + install (`requirements.txt`, `package.json`) —
   changes occasionally
4. Your actual application code — changes constantly

**NEXT:** `04_volumes_bind_mounts` — skip the rebuild entirely during
development by mounting your code straight into the container.
