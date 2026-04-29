package com.example.grpc.service;

import com.example.grpc.proto.*;
import io.grpc.Status;
import io.grpc.StatusRuntimeException;
import io.grpc.stub.StreamObserver;
import lombok.extern.slf4j.Slf4j;
import net.devh.boot.grpc.server.service.GrpcService;

import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.CopyOnWriteArrayList;

@GrpcService
@Slf4j
public class OrderGrpcService extends OrderServiceGrpc.OrderServiceImplBase {

    private final List<Order> orderStore = new CopyOnWriteArrayList<>();

    @Override
    public void createOrder(CreateOrderRequest request, StreamObserver<CreateOrderResponse> responseObserver) {
        try {
            if (request.getItem() == null || request.getItem().isBlank()) {
                responseObserver.onError(new StatusRuntimeException(Status.INVALID_ARGUMENT.withDescription("Item must not be blank")));
                return;
            }
            if (request.getQuantity() <= 0) {
                responseObserver.onError(new StatusRuntimeException(Status.INVALID_ARGUMENT.withDescription("Quantity must be greater than 0")));
                return;
            }
            if (request.getCustomer() == null || request.getCustomer().isBlank()) {
                responseObserver.onError(new StatusRuntimeException(Status.INVALID_ARGUMENT.withDescription("Customer must not be blank")));
                return;
            }

            log.info("Creating order: item={}, quantity={}, customer={}", request.getItem(), request.getQuantity(), request.getCustomer());
            String orderId = UUID.randomUUID().toString();
            Order order = Order.newBuilder()
                .setOrderId(orderId)
                .setItem(request.getItem())
                .setQuantity(request.getQuantity())
                .setCustomer(request.getCustomer())
                .setStatus("CREATED")
                .setTimestamp(System.currentTimeMillis())
                .build();
            orderStore.add(order);
            CreateOrderResponse response = CreateOrderResponse.newBuilder()
                .setOrderId(orderId)
                .setStatus("CREATED")
                .setTimestamp(System.currentTimeMillis())
                .build();
            responseObserver.onNext(response);
            responseObserver.onCompleted();
        } catch (StatusRuntimeException e) {
            responseObserver.onError(e);
        } catch (Exception e) {
            log.error("Error creating order", e);
            responseObserver.onError(Status.UNAVAILABLE.withCause(e).asRuntimeException());
        }
    }

    @Override
    public void getOrders(GetOrdersRequest request, StreamObserver<Order> responseObserver) {
        try {
            log.info("Getting orders for customer: {}", request.getCustomer());
            for (Order order : orderStore) {
                if (order.getCustomer().equals(request.getCustomer())) {
                    responseObserver.onNext(order);
                }
            }
            responseObserver.onCompleted();
        } catch (Exception e) {
            log.error("Error getting orders", e);
            responseObserver.onError(Status.UNAVAILABLE.withCause(e).asRuntimeException());
        }
    }

    @Override
    public StreamObserver<CreateOrderRequest> bulkCreateOrders(StreamObserver<BulkCreateResponse> responseObserver) {
        List<String> orderIds = new ArrayList<>();
        return new StreamObserver<>() {
            @Override
            public void onNext(CreateOrderRequest request) {
                String orderId = UUID.randomUUID().toString();
                Order order = Order.newBuilder()
                    .setOrderId(orderId)
                    .setItem(request.getItem())
                    .setQuantity(request.getQuantity())
                    .setCustomer(request.getCustomer())
                    .setStatus("CREATED")
                    .setTimestamp(System.currentTimeMillis())
                    .build();
                orderStore.add(order);
                orderIds.add(orderId);
                log.info("Bulk order created: {}", orderId);
            }

            @Override
            public void onError(Throwable t) {
                log.error("Bulk create error", t);
                responseObserver.onError(t);
            }

            @Override
            public void onCompleted() {
                BulkCreateResponse response = BulkCreateResponse.newBuilder()
                    .setTotalCreated(orderIds.size())
                    .addAllOrderIds(orderIds)
                    .build();
                responseObserver.onNext(response);
                responseObserver.onCompleted();
            }
        };
    }

    @Override
    public StreamObserver<ChatMessage> chat(StreamObserver<ChatMessage> responseObserver) {
        return new StreamObserver<>() {
            @Override
            public void onNext(ChatMessage message) {
                log.info("Chat: {} -> {}", message.getSender(), message.getContent());
                ChatMessage echo = ChatMessage.newBuilder()
                    .setSender("SERVER")
                    .setContent("Echo: " + message.getContent())
                    .setTimestamp(System.currentTimeMillis())
                    .build();
                responseObserver.onNext(echo);
            }

            @Override
            public void onError(Throwable t) {
                log.error("Chat error", t);
                responseObserver.onError(t);
            }

            @Override
            public void onCompleted() {
                responseObserver.onCompleted();
            }
        };
    }
}
