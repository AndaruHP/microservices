from prometheus_client import Counter, Gauge, Histogram, generate_latest, CONTENT_TYPE_LATEST
from fastapi.responses import Response
import time

orders_created = Counter(
    "orders_created_total",
    "Total number of orders created",
    ["product"]
)

orders_in_progress = Gauge(
    "orders_in_progress",
    "Number of orders currently being processed"
)

order_processing_time = Histogram(
    "order_processing_seconds",
    "Time spent processing an order",
    buckets=[0.01, 0.05, 0.1, 0.25, 0.5, 1.0]
)


async def collect_metrics():
    return Response(
        content=generate_latest().decode("utf-8"),
        media_type=CONTENT_TYPE_LATEST
    )


class Timer:
    def __init__(self, metric: Histogram):
        self._metric = metric
        self._start: float = 0

    def __enter__(self):
        self._start = time.perf_counter()
        return self

    def __exit__(self, *args):
        self._metric.observe(time.perf_counter() - self._start)
