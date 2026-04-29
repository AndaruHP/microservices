import logging
import uuid
from concurrent import futures

import grpc

from grpc_interceptor import GrpcInterceptor

logger = logging.getLogger(__name__)

orders_db = []


class OrderServiceServicer:
    def __init__(self, stub_class=None):
        self.stub_class = stub_class

    def CreateOrder(self, request, context):
        order_id = str(uuid.uuid4())
        order = {
            "order_id": order_id,
            "customer": request.customer,
            "item": request.item,
            "quantity": request.quantity,
            "status": "created",
        }
        orders_db.append(order)
        logger.info("Created order_id=%s for customer=%s", order_id, request.customer)
        return self._make_response(order)

    def GetOrdersByCustomer(self, request, context):
        for order in orders_db:
            if order["customer"] == request.customer:
                yield self._make_response(order)

    def BatchCreateOrders(self, request_iterator, context):
        order_ids = []
        for req in request_iterator:
            order_id = str(uuid.uuid4())
            order = {
                "order_id": order_id,
                "customer": req.customer,
                "item": req.item,
                "quantity": req.quantity,
                "status": "created",
            }
            orders_db.append(order)
            order_ids.append(order_id)
        return self._make_batch_response(len(order_ids), order_ids)

    def Chat(self, request_iterator, context):
        for msg in request_iterator:
            logger.info("[Chat] %s: %s", msg.sender, msg.text)
            yield self._make_chat_message("server", f"Echo: {msg.text}")

    def _make_response(self, order):
        if self.stub_class:
            return self.stub_class.OrderResponse(**order)
        return order

    def _make_batch_response(self, total, ids):
        if self.stub_class:
            return self.stub_class.BatchResponse(total_created=total, order_ids=ids)
        return {"total_created": total, "order_ids": ids}

    def _make_chat_message(self, sender, text):
        if self.stub_class:
            return self.stub_class.ChatMessage(sender=sender, text=text)
        return {"sender": sender, "text": text}


def serve(port=9090):
    interceptor = GrpcInterceptor()
    server = grpc.server(futures.ThreadPoolExecutor(max_workers=10), interceptors=[interceptor])

    try:
        import order_pb2_grpc
        servicer = OrderServiceServicer(order_pb2_grpc)
        order_pb2_grpc.add_OrderServiceServicer_to_server(servicer, server)
    except ImportError:
        logger.warning("Generated proto files not found. Run: python -m grpc_tools.protoc ...")
        return server

    server.add_insecure_port(f"[::]:{port}")
    server.start()
    logger.info("gRPC server started on port %s", port)
    return server
