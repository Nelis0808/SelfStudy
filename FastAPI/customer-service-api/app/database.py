"""
database.py — the ONE place that knows how to talk to SQLite.

Everything else in the app (routers, models) imports from here rather
than opening its own connections. This mirrors how you'd structure
db.py in a Flask + SQLAlchemy project.
"""

from pathlib import Path

from sqlalchemy import create_engine
from sqlalchemy.orm import DeclarativeBase, Session, sessionmaker

DB_PATH = Path(__file__).parent / "customer_service.db"
DATABASE_URL = f"sqlite:///{DB_PATH}"

# check_same_thread=False is needed because SQLite by default only allows
# the thread that created a connection to use it, but FastAPI may serve
# a request on a different worker thread.
engine = create_engine(DATABASE_URL, connect_args={"check_same_thread": False})

SessionLocal = sessionmaker(autocommit=False, autoflush=False, bind=engine)


class Base(DeclarativeBase):
    """Base class all ORM models inherit from."""
    pass


def get_db():
    """
    FastAPI dependency: gives each request its own DB session and
    guarantees it's closed afterward, success or failure.
    Use it like: def route(db: Session = Depends(get_db)):
    """
    db = SessionLocal()
    try:
        yield db
    finally:
        db.close()
