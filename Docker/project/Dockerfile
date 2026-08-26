# Containerizes FastAPI/customer-service-api from this repo.
# Build context (see docker-compose.yml) points at that folder directly,
# so paths below are relative to customer-service-api/, not to this file.

FROM python:3.12-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1

WORKDIR /code

# Dependencies first — see lessons/03 for why this ordering matters.
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# Then the actual application code.
COPY app/ ./app/

# Run as a non-root user rather than the default root.
RUN useradd -m appuser
USER appuser

EXPOSE 8000

# --host 0.0.0.0 is required — without it, uvicorn only listens on
# localhost INSIDE the container, which is unreachable from outside it.
CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8000"]
