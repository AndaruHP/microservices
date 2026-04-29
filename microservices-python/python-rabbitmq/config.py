RABBITMQ_HOST = "localhost"
RABBITMQ_PORT = 5672
RABBITMQ_USER = "guest"
RABBITMQ_PASS = "guest"

EXCHANGE_NAME = "order_exchange"
EXCHANGE_TYPE = "topic"
QUEUE_NAME = "order_queue"
ROUTING_KEY = "order.created"

DLX_EXCHANGE = "dlx_exchange"
DLX_QUEUE = "dlq_queue"
DLX_ROUTING_KEY = "dlq"
