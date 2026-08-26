# ---- Stage 1: "builder" — has everything needed to INSTALL dependencies ----
FROM python:3.12 AS builder
WORKDIR /app
COPY requirements.txt .
# Install into a local folder we can copy out later, instead of system-wide.
RUN pip install --no-cache-dir --prefix=/install -r requirements.txt

# ---- Stage 2: the actual final image — small, and only has what's needed to RUN ----
FROM python:3.12-slim
WORKDIR /app

# Copy ONLY the installed packages from the builder stage — none of the
# build tooling that installing them may have required.
COPY --from=builder /install /usr/local
COPY app.py .

CMD ["python", "app.py"]
