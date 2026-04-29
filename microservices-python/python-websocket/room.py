import logging

logger = logging.getLogger(__name__)

rooms: set = set()


def create_room(name: str) -> bool:
    if name in rooms:
        return False
    rooms.add(name)
    logger.info("Room created: %s", name)
    return True


def delete_room(name: str) -> bool:
    if name not in rooms:
        return False
    rooms.discard(name)
    logger.info("Room deleted: %s", name)
    return True


def list_rooms() -> list:
    return sorted(rooms)
