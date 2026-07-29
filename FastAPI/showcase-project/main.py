"""
FastAPI Showcase — "Weather Fleet Dashboard"
==============================================

This one app is built to make FastAPI's three biggest advantages over
Flask *visible*, not just described:

  1. ASYNC CONCURRENCY
     /fetch-sync  hits 8 simulated weather stations ONE AT A TIME (blocking)
     /fetch-async hits the SAME 8 stations ALL AT ONCE (async/await)
     The time difference is dramatic and immediate — this is the single
     clearest reason people reach for FastAPI over Flask for I/O-heavy work.

  2. AUTOMATIC VALIDATION + DOCS
     POST /stations is guarded by a Pydantic model with real constraints
     (lat/lon ranges, name length). Try breaking it in /docs and watch
     FastAPI reject bad input with zero validation code written by you.

  3. WEBSOCKETS
     /ws/live streams each station's result to the browser the INSTANT
     it arrives, rather than waiting for the whole batch — built directly
     into FastAPI/Starlette, no extra framework needed.

Run with:
    uvicorn main:app --reload

Then open:
    http://127.0.0.1:8000        <- the live dashboard UI
    http://127.0.0.1:8000/docs   <- interactive API docs
"""

import asyncio
import random
import time

from fastapi import FastAPI, HTTPException, WebSocket, WebSocketDisconnect
from fastapi.responses import HTMLResponse
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel, Field

app = FastAPI(
    title="FastAPI Showcase — Weather Fleet Dashboard",
    description="A live demo of async concurrency, validation, and WebSockets.",
)

app.mount("/static", StaticFiles(directory="static"), name="static")


# ---------- Simulated "weather stations" (pretend external APIs) ----------
STATIONS = [
    {"id": 1, "name": "Amsterdam"},
    {"id": 2, "name": "Reykjavik"},
    {"id": 3, "name": "Nairobi"},
    {"id": 4, "name": "Singapore"},
    {"id": 5, "name": "Santiago"},
    {"id": 6, "name": "Vancouver"},
    {"id": 7, "name": "Cairo"},
    {"id": 8, "name": "Wellington"},
]


def fake_reading():
    return {
        "temperature_c": round(random.uniform(-10, 38), 1),
        "condition": random.choice(["clear", "cloudy", "rain", "storm", "snow"]),
    }


# ---------- SYNC version: blocking, one station at a time ----------
def fetch_station_sync(station: dict) -> dict:
    """Simulates a slow network call using a BLOCKING sleep.
    While this runs, the entire server thread is stuck doing nothing else."""
    time.sleep(0.5)  # pretend this is a slow HTTP request to a weather API
    return {**station, **fake_reading()}


@app.get("/fetch-sync", tags=["1. Async vs Sync"])
def fetch_all_sync():
    """
    Fetches all 8 stations ONE AT A TIME using blocking calls.
    8 stations x 0.5s each = ~4.0 seconds, no matter what.
    """
    start = time.perf_counter()
    results = [fetch_station_sync(s) for s in STATIONS]
    elapsed = time.perf_counter() - start
    return {"mode": "sync (blocking)", "elapsed_seconds": round(elapsed, 2), "results": results}


# ---------- ASYNC version: all stations concurrently ----------
async def fetch_station_async(station: dict) -> dict:
    """Simulates the same slow network call, but with a non-blocking sleep.
    While this 'waits', the event loop is free to work on the other 7
    requests at the same time."""
    await asyncio.sleep(0.5)
    return {**station, **fake_reading()}


@app.get("/fetch-async", tags=["1. Async vs Sync"])
async def fetch_all_async():
    """
    Fetches all 8 stations CONCURRENTLY using async/await.
    8 stations that each take 0.5s finish in ~0.5s TOTAL, because they
    all run at the same time instead of queuing up.
    """
    start = time.perf_counter()
    results = await asyncio.gather(*(fetch_station_async(s) for s in STATIONS))
    elapsed = time.perf_counter() - start
    return {"mode": "async (concurrent)", "elapsed_seconds": round(elapsed, 2), "results": results}


# ---------- Validation showcase ----------
class StationCreate(BaseModel):
    name: str = Field(min_length=2, max_length=50, description="Station display name")
    latitude: float = Field(ge=-90, le=90, description="Must be a real latitude")
    longitude: float = Field(ge=-180, le=180, description="Must be a real longitude")
    altitude_m: int = Field(ge=-500, le=9000, description="Meters above sea level")


class StationOut(StationCreate):
    id: int


@app.post("/stations", response_model=StationOut, status_code=201, tags=["2. Validation"])
def add_station(station: StationCreate):
    """
    Try this in /docs with bad input on purpose:
        {"name": "X", "latitude": 999, "longitude": -400, "altitude_m": 50000}
    FastAPI rejects every field with a specific reason, before this
    function body even runs — no manual `if` checks anywhere.
    """
    new_id = len(STATIONS) + random.randint(100, 999)
    return {"id": new_id, **station.model_dump()}


# ---------- WebSocket showcase: live streaming results ----------
@app.websocket("/ws/live")
async def websocket_live_fetch(websocket: WebSocket):
    """
    Streams each station's result to the browser THE MOMENT it's ready,
    instead of making the client wait for the full batch like a normal
    HTTP response would. Refresh the dashboard and watch cards light up
    one by one, out of order, as soon as each "station" responds.
    """
    await websocket.accept()
    try:
        async def fetch_and_send(station: dict):
            await asyncio.sleep(random.uniform(0.2, 2.0))  # variable "network" delay
            result = {**station, **fake_reading()}
            await websocket.send_json(result)

        await asyncio.gather(*(fetch_and_send(s) for s in STATIONS))
        await websocket.send_json({"done": True})
    except WebSocketDisconnect:
        pass


@app.get("/", response_class=HTMLResponse, tags=["dashboard"])
def dashboard():
    with open("static/index.html") as f:
        return f.read()
