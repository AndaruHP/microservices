import logging
from typing import List, AsyncGenerator
from repository import get_pool
from models import UserCreate, UserUpdate, UserResponse
from datetime import datetime

logger = logging.getLogger(__name__)


class UserService:
    @staticmethod
    async def create_user(user: UserCreate) -> UserResponse:
        pool = await get_pool()
        async with pool.acquire() as conn:
            row = await conn.fetchrow(
                "INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id, name, email, created_at",
                user.name, user.email,
            )
            logger.info(f"User created: {row['id']}")
            return UserResponse(
                id=row["id"],
                name=row["name"],
                email=row["email"],
                created_at=row["created_at"],
            )

    @staticmethod
    async def get_user(user_id: int) -> UserResponse:
        pool = await get_pool()
        async with pool.acquire() as conn:
            row = await conn.fetchrow(
                "SELECT id, name, email, created_at FROM users WHERE id = $1",
                user_id,
            )
            if not row:
                from fastapi import HTTPException
                raise HTTPException(status_code=404, detail="User not found")
            return UserResponse(
                id=row["id"],
                name=row["name"],
                email=row["email"],
                created_at=row["created_at"],
            )

    @staticmethod
    async def update_user(user_id: int, user: UserUpdate) -> UserResponse:
        pool = await get_pool()
        async with pool.acquire() as conn:
            updates = user.model_dump(exclude_none=True)
            if not updates:
                from fastapi import HTTPException
                raise HTTPException(status_code=400, detail="No fields to update")
            set_clause = ", ".join(f"{k} = ${i+1}" for i, k in enumerate(updates.keys()))
            values = list(updates.values())
            values.append(user_id)
            row = await conn.fetchrow(
                f"UPDATE users SET {set_clause} WHERE id = ${len(values)} RETURNING id, name, email, created_at",
                *values,
            )
            if not row:
                from fastapi import HTTPException
                raise HTTPException(status_code=404, detail="User not found")
            logger.info(f"User updated: {row['id']}")
            return UserResponse(
                id=row["id"],
                name=row["name"],
                email=row["email"],
                created_at=row["created_at"],
            )

    @staticmethod
    async def delete_user(user_id: int) -> dict:
        pool = await get_pool()
        async with pool.acquire() as conn:
            result = await conn.execute(
                "DELETE FROM users WHERE id = $1", user_id,
            )
            if result == "DELETE 0":
                from fastapi import HTTPException
                raise HTTPException(status_code=404, detail="User not found")
            logger.info(f"User deleted: {user_id}")
            return {"message": "User deleted", "id": user_id}

    @staticmethod
    async def search_users(query: str) -> List[UserResponse]:
        pool = await get_pool()
        async with pool.acquire() as conn:
            rows = await conn.fetch(
                "SELECT id, name, email, created_at FROM users WHERE name ILIKE $1 OR email ILIKE $1",
                f"%{query}%",
            )
            return [
                UserResponse(id=r["id"], name=r["name"], email=r["email"], created_at=r["created_at"])
                for r in rows
            ]

    @staticmethod
    async def stream_users() -> AsyncGenerator[UserResponse, None]:
        pool = await get_pool()
        async with pool.acquire() as conn:
            async for row in conn.cursor("SELECT id, name, email, created_at FROM users ORDER BY id"):
                yield UserResponse(
                    id=row[0],
                    name=row[1],
                    email=row[2],
                    created_at=row[3],
                )

    @staticmethod
    async def count_users() -> int:
        pool = await get_pool()
        async with pool.acquire() as conn:
            count = await conn.fetchval("SELECT COUNT(*) FROM users")
            return count

    @staticmethod
    async def bulk_create(users: list[UserCreate]) -> List[UserResponse]:
        pool = await get_pool()
        results = []
        async with pool.acquire() as conn:
            async with conn.transaction():
                for user in users:
                    row = await conn.fetchrow(
                        "INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id, name, email, created_at",
                        user.name, user.email,
                    )
                    results.append(
                        UserResponse(
                            id=row["id"],
                            name=row["name"],
                            email=row["email"],
                            created_at=row["created_at"],
                        )
                    )
        logger.info(f"Bulk created {len(results)} users")
        return results


user_service = UserService()
