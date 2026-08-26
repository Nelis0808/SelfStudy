# Start from an official, minimal Python image.
FROM python:3.12-slim

# Everything below runs relative to /app inside the container.
WORKDIR /app

# Copy our one file in.
COPY app.py .

# What runs when someone does `docker run hello-docker`.
CMD ["python", "app.py"]
