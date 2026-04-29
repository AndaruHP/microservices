from fastapi import APIRouter
import time
import os

router = APIRouter()


@router.get("/health")
async def health_check():
    return {
        "status": "healthy",
        "timestamp": time.time(),
        "uptime_seconds": time.time() - _START_TIME,
        "pid": os.getpid()
    }


_START_TIME = time.time()
