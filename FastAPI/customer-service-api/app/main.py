"""
main.py — the entrypoint that wires everything together.

Run from the customer-service-api/ folder with:
    uvicorn app.main:app --reload

Then visit:
    http://127.0.0.1:8000/docs
"""

from fastapi import FastAPI

from app.database import Base, engine
from app.routers import customers, tickets

# Create tables on startup if they don't exist yet.
# (For real projects, use Alembic migrations instead of this shortcut.)
Base.metadata.create_all(bind=engine)

app = FastAPI(
    title="Customer Service API",
    description=(
        "A small customer service system: customers + support tickets, "
        "with an authenticated staff view and a masked public view. "
        "Built as a learning project — see /docs for everything available."
    ),
    version="1.0.0",
)

app.include_router(customers.router)
app.include_router(tickets.router)


@app.get("/", tags=["health"])
def root():
    return {
        "status": "ok",
        "docs": "/docs",
        "hint": "Authenticate with X-API-Key: staff-secret-key-123 for staff endpoints",
    }
