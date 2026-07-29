"""
LESSON 2 — Pydantic models: validating JSON request bodies
============================================================

Run with:
    uvicorn 02_pydantic_models:app --reload

In Flask, to accept JSON you'd do something like:
    data = request.get_json()
    name = data.get("name")
    email = data.get("email")
    # ...then write manual "if not email or '@' not in email: return error" checks

In FastAPI you describe the SHAPE of the data once, as a class, and
FastAPI + Pydantic do all the validation, type conversion, and error
messages for you.
"""

from fastapi import FastAPI
from pydantic import BaseModel, EmailStr, Field

app = FastAPI(title="Customer Service API - Lesson 2")


# --- Define the "shape" of a customer using Pydantic ---
# This is the FastAPI equivalent of defining a form/schema by hand in Flask.
class CustomerCreate(BaseModel):
    full_name: str = Field(min_length=2, max_length=100)
    email: EmailStr  # validates real email format automatically
    phone: str | None = None  # optional field, defaults to None
    age: int = Field(gt=0, lt=120)  # gt = greater than, lt = less than


# --- A separate model for what we SEND BACK ---
# Notice: no "age" restriction needed here, and we can add fields
# like `id` that only exist after creation. Splitting "input" vs
# "output" models is a common and very useful FastAPI pattern,
# especially once we start hiding sensitive data in later lessons.
class CustomerOut(BaseModel):
    id: int
    full_name: str
    email: EmailStr


# Pretend database: just a list, for now (Lesson 4 introduces real SQLite)
fake_db: list[dict] = []


@app.post("/customers", response_model=CustomerOut)
def create_customer(customer: CustomerCreate):
    """
    FastAPI reads the `customer: CustomerCreate` type hint and:
      1. Parses the incoming JSON body
      2. Validates every field against the rules above
      3. Gives you a real Python object (customer.full_name, customer.email, ...)
         with autocomplete in your editor
      4. If validation fails, returns a detailed 422 error WITHOUT running
         a single line of this function's code
    """
    new_customer = {
        "id": len(fake_db) + 1,
        "full_name": customer.full_name,
        "email": customer.email,
        "phone": customer.phone,
        "age": customer.age,
    }
    fake_db.append(new_customer)
    # We return a dict, but `response_model=CustomerOut` filters it down
    # to only the fields declared on CustomerOut (id, full_name, email).
    # `age` and `phone` are silently dropped from the response — this is
    # how FastAPI helps you avoid leaking fields you didn't mean to send.
    return new_customer


@app.get("/customers", response_model=list[CustomerOut])
def list_customers():
    return fake_db


"""
TRY THIS:
1. Run the server, go to /docs
2. Expand POST /customers, click "Try it out"
3. Submit invalid data on purpose:
     {"full_name": "A", "email": "not-an-email", "age": 200}
   Look at the response: FastAPI tells you exactly which fields failed
   and why, field by field. You wrote zero validation code for this.
4. Now submit valid data and then GET /customers — notice the response
   never includes "age" or "phone", even though we stored them, because
   of response_model=CustomerOut.

NEXT: 03_status_codes_errors.py — controlling status codes and returning
clean errors (e.g. 404 when a customer doesn't exist).
"""
