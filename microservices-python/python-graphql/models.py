from pydantic import BaseModel
from typing import Optional


class BookModel(BaseModel):
    id: int
    title: str
    author_id: int
    author_name: str
    price: float


class AuthorModel(BaseModel):
    id: int
    name: str
    country: str


BOOKS_DB: list[BookModel] = [
    BookModel(id=1, title="FastAPI in Action", author_id=1, author_name="John Smith", price=29.99),
    BookModel(id=2, title="Python Microservices", author_id=2, author_name="Jane Doe", price=39.99),
    BookModel(id=3, title="GraphQL Essentials", author_id=1, author_name="John Smith", price=24.99),
]

AUTHORS_DB: list[AuthorModel] = [
    AuthorModel(id=1, name="John Smith", country="USA"),
    AuthorModel(id=2, name="Jane Doe", country="UK"),
]
