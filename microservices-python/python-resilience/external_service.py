import asyncio
import logging

logger = logging.getLogger(__name__)

_fail_enabled = False
_call_count = 0


async def external_service_call():
    global _call_count
    _call_count += 1
    await asyncio.sleep(0.1)
    if _fail_enabled:
        logger.error("External service failed!")
        raise Exception("External service error")
    logger.info(f"External service call #{_call_count} succeeded")
    return {"status": "ok", "call_count": _call_count}


def enable_failure():
    global _fail_enabled
    _fail_enabled = True
    logger.info("Failure mode enabled for external service")


def disable_failure():
    global _fail_enabled
    _fail_enabled = False
    logger.info("Failure mode disabled for external service")


def get_call_count():
    return _call_count
