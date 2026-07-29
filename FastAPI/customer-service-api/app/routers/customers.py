"""
routers/customers.py — every endpoint about customers.

APIRouter lets you split a big app into pieces (like Flask Blueprints)
and then `include_router` them into the main app in main.py.
"""

from fastapi import APIRouter, Depends, HTTPException, status
from sqlalchemy.exc import IntegrityError
from sqlalchemy.orm import Session

from app import models, schemas
from app.database import get_db
from app.security import mask_phone, require_api_key

router = APIRouter(prefix="/customers", tags=["customers"])


@router.post(
    "",
    response_model=schemas.CustomerFull,
    status_code=status.HTTP_201_CREATED,
    dependencies=[Depends(require_api_key)],
    summary="Create a customer (staff only)",
)
def create_customer(customer: schemas.CustomerCreate, db: Session = Depends(get_db)):
    db_customer = models.Customer(**customer.model_dump())
    db.add(db_customer)
    try:
        db.commit()
    except IntegrityError:
        db.rollback()
        raise HTTPException(status_code=409, detail="Email already exists")
    db.refresh(db_customer)
    return db_customer


@router.get(
    "/{customer_id}",
    response_model=schemas.CustomerFull,
    dependencies=[Depends(require_api_key)],
    summary="Get full customer record (staff only)",
)
def get_customer_full(customer_id: int, db: Session = Depends(get_db)):
    customer = db.get(models.Customer, customer_id)
    if customer is None:
        raise HTTPException(status_code=404, detail="Customer not found")
    return customer


@router.get(
    "/{customer_id}/public",
    response_model=schemas.CustomerPublic,
    summary="Get a masked public view of a customer (no auth required)",
)
def get_customer_public(customer_id: int, db: Session = Depends(get_db)):
    customer = db.get(models.Customer, customer_id)
    if customer is None:
        raise HTTPException(status_code=404, detail="Customer not found")
    return schemas.CustomerPublic(
        id=customer.id,
        full_name=customer.full_name,
        phone_masked=mask_phone(customer.phone),
    )


@router.delete(
    "/{customer_id}",
    status_code=status.HTTP_204_NO_CONTENT,
    dependencies=[Depends(require_api_key)],
    summary="Delete a customer and their tickets (staff only)",
)
def delete_customer(customer_id: int, db: Session = Depends(get_db)):
    customer = db.get(models.Customer, customer_id)
    if customer is None:
        raise HTTPException(status_code=404, detail="Customer not found")
    db.delete(customer)  # cascade="all, delete-orphan" also removes their tickets
    db.commit()
    return None
