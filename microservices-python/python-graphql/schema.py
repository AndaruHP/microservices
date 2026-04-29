import strawberry
from strawberry.types import Info
from typing import List, Optional
import asyncio


@strawberry.type
class Book:
    id: strawberry.ID
    title: str
    author_id: int
    author_name: str
    price: float


@strawberry.type
class Author:
    id: strawberry.ID
    name: str
    country: str


@strawberry.input
class CreateBookInput:
    title: str
    author_id: int
    author_name: str
    price: float


books_db = [
    Book(id=strawberry.ID(1), title="FastAPI in Action", author_id=1, author_name="John Smith", price=29.99),
    Book(id=strawberry.ID(2), title="Python Microservices", author_id=2, author_name="Jane Doe", price=39.99),
    Book(id=strawberry.ID(3), title="GraphQL Essentials", author_id=1, author_name="John Smith", price=24.99),
]

authors_db = [
    Author(id=strawberry.ID(1), name="John Smith", country="USA"),
    Author(id=strawberry.ID(2), name="Jane Doe", country="UK"),
]


books_by_author_cache: dict[int, List[Book]] = {}


async def load_books_by_author(author_id: int) -> List[Book]:
    if author_id not in books_by_author_cache:
        books_by_author_cache[author_id] = [b for b in books_db if b.author_id == author_id]
    return books_by_author_cache[author_id]


@strawberry.type
class Query:
    @strawberry.field
    async def books(self) -> List[Book]:
        return books_db

    @strawberry.field
    async def book(self, info: Info, id: strawberry.ID) -> Optional[Book]:
        for book in books_db:
            if book.id == id:
                return book
        return None

    @strawberry.field
    async def authors(self) -> List[Author]:
        return authors_db

    @strawberry.field
    async def books_by_author(self, info: Info, author_id: int) -> List[Book]:
        return await load_books_by_author(author_id)


@strawberry.type
class Mutation:
    @strawberry.mutation
    async def create_book(self, info: Info, input: CreateBookInput) -> Book:
        new_id = strawberry.ID(max(int(b.id) for b in books_db) + 1)
        new_book = Book(
            id=new_id,
            title=input.title,
            author_id=input.author_id,
            author_name=input.author_name,
            price=input.price,
        )
        books_db.append(new_book)
        return new_book

    @strawberry.mutation
    async def delete_book(self, info: Info, id: strawberry.ID) -> bool:
        for i, book in enumerate(books_db):
            if book.id == id:
                books_db.pop(i)
                return True
        return False


schema = strawberry.Schema(query=Query, mutation=Mutation)
