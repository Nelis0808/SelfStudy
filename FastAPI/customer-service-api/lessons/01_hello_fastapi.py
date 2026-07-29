"""
LESSON 1 — Your first FastAPI app
==================================

Run this file with:
    uvicorn 01_hello_fastapi:app --reload

Then open in your browser:
    http://127.0.0.1:8000            <- the actual app
    http://127.0.0.1:8000/docs       <- auto-generated interactive docs (Swagger UI)
    http://127.0.0.1:8000/redoc      <- alternative auto-generated docs

THE BIG DIFFERENCE FROM FLASK:
In Flask you write a route and the request/response are just dicts/strings
you handle by hand. In FastAPI, you write a normal Python function with
type hints, and FastAPI reads those hints to:
    1. Validate incoming data automatically
    2. Convert types automatically (e.g. "5" in a URL becomes int 5)
    3. Generate interactive API documentation for free
No extra libraries, no manual validation code. This is the core idea
you'll see repeated in every lesson.
"""

from fastapi import FastAPI

# This one line replaces Flask's `app = Flask(__name__)`.
app = FastAPI(
    title="Customer Service API - Lesson 1",
    description="The absolute basics: routes, path params, query params.",
)


# --- A basic route, just like Flask's @app.route("/") ---
@app.get("/")
def read_root():
    return {"message": "Welcome to the Customer Service API"}


# --- Path parameters ---
# In Flask:   @app.route("/customers/<int:customer_id>")
# In FastAPI: the type hint `customer_id: int` does the conversion AND validation.
# Try visiting /customers/abc in your browser — FastAPI rejects it automatically
# with a clear JSON error, before your code even runs.
@app.get("/customers/{customer_id}")
def get_customer(customer_id: int):
    return {"customer_id": customer_id, "note": "This id was validated as an int for free"}


# --- Query parameters ---
# Anything NOT in the path (like ?active=true) is a query parameter.
# FastAPI detects this automatically just from the function signature.
# `active: bool = True` means it's optional and defaults to True.
@app.get("/customers")
def list_customers(active: bool = True, limit: int = 10):
    return {
        "active_only": active,
        "limit": limit,
        "note": "Try: /customers?active=false&limit=5",
    }


# --- A route with multiple path params ---
@app.get("/customers/{customer_id}/tickets/{ticket_id}")
def get_ticket(customer_id: int, ticket_id: int):
    return {"customer_id": customer_id, "ticket_id": ticket_id}


"""
TRY THIS:
1. Run the server (command at the top of this file).
2. Go to /docs and click "Try it out" on any endpoint. You get a full
   interactive UI for free, generated from your type hints and docstrings.
3. Visit /customers/abc in your browser (not /docs, the raw URL).
   Notice you get a structured 422 error explaining exactly what's wrong,
   with zero code written by you to produce it.

NEXT: 02_pydantic_models.py — sending structured data (JSON bodies) instead
of just reading from the URL.
"""
