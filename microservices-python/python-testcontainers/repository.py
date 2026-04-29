import sqlite3
import uuid
import logging
from typing import Optional
from contextlib import contextmanager

logger = logging.getLogger(__name__)

_db_path: str = ":memory:"


def init_db(db_path: str = ":memory:") -> None:
    global _db_path
    _db_path = db_path
    with get_connection() as conn:
        conn.execute("""
            CREATE TABLE IF NOT EXISTS products (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                price REAL NOT NULL,
                stock INTEGER NOT NULL DEFAULT 0
            )
        """)
        conn.commit()
    logger.info("Database initialized")


@contextmanager
def get_connection():
    conn = sqlite3.connect(_db_path)
    conn.row_factory = sqlite3.Row
    try:
        yield conn
    finally:
        conn.close()


async def create_product(name: str, price: float, stock: int) -> dict:
    product_id = str(uuid.uuid4())
    with get_connection() as conn:
        conn.execute(
            "INSERT INTO products (id, name, price, stock) VALUES (?, ?, ?, ?)",
            (product_id, name, price, stock)
        )
        conn.commit()
    logger.info(f"Product created: {product_id}")
    return {"id": product_id, "name": name, "price": price, "stock": stock}


async def get_product(product_id: str) -> Optional[dict]:
    with get_connection() as conn:
        row = conn.execute(
            "SELECT * FROM products WHERE id = ?", (product_id,)
        ).fetchone()
    if row:
        return dict(row)
    return None


async def update_product(product_id: str, name: Optional[str], price: Optional[float], stock: Optional[int]) -> Optional[dict]:
    existing = await get_product(product_id)
    if not existing:
        return None
    new_name = name if name is not None else existing["name"]
    new_price = price if price is not None else existing["price"]
    new_stock = stock if stock is not None else existing["stock"]
    with get_connection() as conn:
        conn.execute(
            "UPDATE products SET name=?, price=?, stock=? WHERE id=?",
            (new_name, new_price, new_stock, product_id)
        )
        conn.commit()
    return {"id": product_id, "name": new_name, "price": new_price, "stock": new_stock}


async def delete_product(product_id: str) -> bool:
    existing = await get_product(product_id)
    if not existing:
        return False
    with get_connection() as conn:
        conn.execute("DELETE FROM products WHERE id=?", (product_id,))
        conn.commit()
    logger.info(f"Product deleted: {product_id}")
    return True
