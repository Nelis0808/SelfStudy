FROM python:3.12-slim
WORKDIR /app

# Dependencies copied and installed FIRST — this layer only invalidates
# when requirements.txt itself changes.
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# Code copied LAST — this is the layer that changes on every edit,
# so we want it to be the cheapest possible step.
COPY app.py .

CMD ["python", "app.py"]
