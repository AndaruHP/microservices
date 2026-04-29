from schema import books_db, authors_db, Book, Author, strawberry
from strawberry.types import Info
from typing import List, Optional


async def resolve_books() -> List[Book]:
    return books_db


async def resolve_book(info: Info, id: strawberry.ID) -> Optional[Book]:
    for book in books_db:
        if book.id == id:
            return book
    return None


async def resolve_authors() -> List[Author]:
    return authors_db


async def resolve_books_by_author(author_id: int) -> List[Book]:
    return [b for b in books_db if b.author_id == author_id]


async def create_book(title: str, author_id: int, author_name: str, price: float) -> Book:
    new_id = strawberry.ID(max(int(b.id) for b in books_db) + 1)
    new_book = Book(
        id=new_id,
        title=title,
        author_id=author_id,
        author_name=author_name,
        price=price,
    )
    books_db.append(new_book)
    return new_book


async def delete_book(id: strawberry.ID) -> bool:
    for i, book in enumerate(books_db):
        if book.id == id:
            books_db.pop(i)
            return True
    return False
