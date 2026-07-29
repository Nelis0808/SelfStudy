"""
security.py — auth dependency + PII helpers, kept in one place so
every router imports the same gate rather than reimplementing checks.
"""

from fastapi import HTTPException, Security, status
from fastapi.security import APIKeyHeader

# In real projects: load from environment variables / a secrets manager,
# and store hashed keys rather than plaintext. Simplified here for learning.
VALID_API_KEYS = {"staff-secret-key-123"}

api_key_header = APIKeyHeader(name="X-API-Key", auto_error=False)


def require_api_key(key: str | None = Security(api_key_header)) -> str:
    if key is None or key not in VALID_API_KEYS:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Missing or invalid API key. Send it as header: X-API-Key",
        )
    return key


def mask_phone(phone: str) -> str:
    """'0612345678' -> '********78'"""
    if len(phone) <= 2:
        return "*" * len(phone)
    return "*" * (len(phone) - 2) + phone[-2:]
