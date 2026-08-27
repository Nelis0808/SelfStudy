# Lesson 6 — Multi-Stage Builds

## The problem

Some dependencies need compilers or build tools to *install*, but
those tools aren't needed to actually *run* the app afterward. If you
install everything in one stage, all that build tooling ships in your
final image — bigger image, bigger attack surface, slower deploys —
even though nothing at runtime ever touches it.

## The fix: multiple `FROM` stages, keep only what you need

A multi-stage Dockerfile has more than one `FROM` line. Each one starts
a fresh stage. Later stages can selectively copy specific files out of
earlier stages — and only what you explicitly copy makes it into the
final image. Everything else from the earlier stage is discarded.

## Look at `Dockerfile` in this folder

```dockerfile
# ---- Stage 1: "builder" ----
FROM python:3.12 AS builder
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir --prefix=/install -r requirements.txt

# ---- Stage 2: the real final image ----
FROM python:3.12-slim
WORKDIR /app
COPY --from=builder /install /usr/local
COPY app.py .
CMD ["python", "app.py"]
```

- Stage 1 (`AS builder`) uses the FULL `python:3.12` image (has more
  built-in tooling) to install dependencies into `/install`.
- Stage 2 starts completely fresh from the SLIM image, and
  `COPY --from=builder` pulls in ONLY the installed packages — not pip's
  cache, not any compilers stage 1 needed, nothing else from stage 1.
- The final image never had that extra tooling in the first place, as
  far as its layers are concerned.

This example's size difference is small (`requests` is pure Python).
The pattern matters much more with packages that need real compilation
(e.g. some data science or crypto libraries) or with compiled
languages like Go/Rust, where the builder stage might be a full 1GB+
toolchain and the final stage is just the compiled binary.

## TRY THIS — compare the sizes

```bash
cd 06_multi_stage_builds

docker build -t multistage-demo .
docker build -f Dockerfile.single-stage -t singlestage-demo .

docker images | Select-String "multistage-demo|singlestage-demo"
```

Compare the `SIZE` column. `singlestage-demo` (built the whole way
through on the full `python:3.12` image) will be noticeably larger
than `multistage-demo`, even though both run the exact same `app.py`
and print the exact same thing.

```bash
docker run --rm multistage-demo
docker run --rm singlestage-demo
```

Same output from both — the size difference is invisible at runtime,
which is exactly the point: you lose nothing functionally, you just
stop shipping tools you never needed in production.

## Remove all containers
```bash
docker ps -aq | ForEach-Object { docker rm -f $_ }
```

## Remove specific (multistage-demo, singlestage-demo) containers
```bash
docker rm -f multistage-demo
docker rm -f singlestage-demo
```

## You've now covered the fundamentals

Go build `project/` — containerizing the real `customer-service-api`
FastAPI project from this repo, using everything from lessons 1–5
(plus you now know when multi-stage builds would help if it grows).
