"""
routers/tickets.py — support tickets, nested under a customer.
"""

from fastapi import APIRouter, Depends, HTTPException, status
from sqlalchemy.orm import Session

from app import models, schemas
from app.database import get_db
from app.security import require_api_key

router = APIRouter(tags=["tickets"], dependencies=[Depends(require_api_key)])


@router.post(
    "/customers/{customer_id}/tickets",
    response_model=schemas.TicketOut,
    status_code=status.HTTP_201_CREATED,
)
def create_ticket(customer_id: int, ticket: schemas.TicketCreate, db: Session = Depends(get_db)):
    customer = db.get(models.Customer, customer_id)
    if customer is None:
        raise HTTPException(status_code=404, detail="Customer not found")

    db_ticket = models.Ticket(customer_id=customer_id, subject=ticket.subject)
    db.add(db_ticket)
    db.commit()
    db.refresh(db_ticket)
    return db_ticket


@router.get("/customers/{customer_id}/tickets", response_model=list[schemas.TicketOut])
def list_tickets(customer_id: int, db: Session = Depends(get_db)):
    customer = db.get(models.Customer, customer_id)
    if customer is None:
        raise HTTPException(status_code=404, detail="Customer not found")
    return customer.tickets


@router.patch("/tickets/{ticket_id}", response_model=schemas.TicketOut)
def update_ticket(ticket_id: int, update: schemas.TicketUpdate, db: Session = Depends(get_db)):
    ticket = db.get(models.Ticket, ticket_id)
    if ticket is None:
        raise HTTPException(status_code=404, detail="Ticket not found")
    ticket.status = update.status.value
    db.commit()
    db.refresh(ticket)
    return ticket
