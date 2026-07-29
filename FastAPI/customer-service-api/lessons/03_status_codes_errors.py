"""
LESSON 3 — Status codes and clean error handling
==================================================

Run with:
    uvicorn 03_status_codes_errors:app --reload

In Flask, returning a custom status code usually looks like:
    return jsonify({"error": "not found"}), 404

FastAPI has a dedicated exception class (HTTPException) that stops
execution and returns a well-formed JSON error, and lets you set the
success status code declaratively on the route decorator itself.
"""

from fastapi import FastAPI, HTTPException, status
from pydantic import BaseModel, EmailStr, Field

app = FastAPI(title="Customer Service API - Lesson 3")


class CustomerCreate(BaseModel):
    full_name: str = Field(min_length=2, max_length=100)
    email: EmailStr


class CustomerOut(BaseModel):
    id: int
    full_name: str
    email: EmailStr


fake_db: dict[int, dict] = {}
next_id = 1


# --- status_code=201 tells FastAPI + the docs this endpoint creates something ---
# (Flask requires you to remember to write `, 201` yourself every time)
@app.post("/customers", response_model=CustomerOut, status_code=status.HTTP_201_CREATED)
def create_customer(customer: CustomerCreate):
    global next_id
    record = {"id": next_id, "full_name": customer.full_name, "email": customer.email}
    fake_db[next_id] = record
    next_id += 1
    return record


@app.get("/customers/{customer_id}", response_model=CustomerOut)
def get_customer(customer_id: int):
    customer = fake_db.get(customer_id)
    if customer is None:
        # This immediately stops the function and returns a 404 with this
        # exact JSON body: {"detail": "Customer 5 was not found"}
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"Customer {customer_id} was not found",
        )
    return customer


@app.delete("/customers/{customer_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_customer(customer_id: int):
    if customer_id not in fake_db:
        raise HTTPException(status_code=404, detail="Customer not found")
    del fake_db[customer_id]
    # 204 No Content means: don't return a body at all. FastAPI enforces this.
    return None


# --- A duplicate-email check to show a "409 Conflict" ---
@app.post("/customers/check-email", status_code=status.HTTP_200_OK)
def check_email_available(email: EmailStr):
    for record in fake_db.values():
        if record["email"] == email:
            raise HTTPException(
                status_code=status.HTTP_409_CONFLICT,
                detail="A customer with this email already exists",
            )
    return {"available": True}


"""
TRY THIS:
1. Create a customer via POST /customers (status should show 201 in /docs)
2. GET /customers/999 (an id that doesn't exist) -> clean 404 JSON error
3. DELETE /customers/1, then GET /customers/1 -> 404 again
4. Notice how every error path is a single raise HTTPException(...) line —
   no need to build the JSON error body by hand.

NEXT: 04_sqlite_basics.py — swapping the fake in-memory dict for a real
SQLite database.
"""
