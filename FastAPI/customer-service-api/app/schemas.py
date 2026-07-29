"""
schemas.py — Pydantic models (the "shape" of data going in/out over HTTP).

Keep these separate from models.py (the DB tables). It's tempting to
merge them, but keeping them separate lets you:
  - accept/return different fields than what's stored (e.g. mask a phone)
  - validate input independently of DB constraints
  - version your API without touching the database
"""

from datetime import datetime
from enum import Enum

from pydantic import BaseModel, ConfigDict, EmailStr, Field


class TicketStatus(str, Enum):
    open = "open"
    in_progress = "in_progress"
    closed = "closed"


# ---------- Customer schemas ----------
class CustomerCreate(BaseModel):
    full_name: str = Field(min_length=2, max_length=100)
    email: EmailStr
    phone: str = Field(min_length=6, max_length=30)


class CustomerPublic(BaseModel):
    """What an unauthenticated caller is allowed to see."""
    id: int
    full_name: str
    phone_masked: str

    model_config = ConfigDict(from_attributes=True)


class CustomerFull(BaseModel):
    """Full record, only for authenticated staff requests."""
    id: int
    full_name: str
    email: EmailStr
    phone: str

    model_config = ConfigDict(from_attributes=True)  # lets us return ORM objects directly


# ---------- Ticket schemas ----------
class TicketCreate(BaseModel):
    subject: str = Field(min_length=3, max_length=200)


class TicketUpdate(BaseModel):
    status: TicketStatus


class TicketOut(BaseModel):
    id: int
    customer_id: int
    subject: str
    status: TicketStatus
    created_at: datetime

    model_config = ConfigDict(from_attributes=True)
