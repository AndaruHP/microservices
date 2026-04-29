package com.example.grpc.rest;

import com.example.grpc.proto.*;
import io.grpc.ManagedChannel;
import io.grpc.ManagedChannelBuilder;
import io.grpc.StatusRuntimeException;
import lombok.extern.slf4j.Slf4j;
import jakarta.annotation.PreDestroy;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;

@RestController
@RequestMapping("/api/orders")
@Slf4j
public class OrderRestController {

    private final OrderServiceGrpc.OrderServiceBlockingStub blockingStub;
    private final ManagedChannel channel;

    public OrderRestController(@Value("${grpc.client.port}") int port) {
        channel = ManagedChannelBuilder.forAddress("localhost", port)
            .usePlaintext()
            .build();
        blockingStub = OrderServiceGrpc.newBlockingStub(channel);
    }

    @PostMapping
    public ResponseEntity<Map<String, String>> createOrder(@RequestBody Map<String, Object> request) {
        try {
            CreateOrderRequest grpcRequest = CreateOrderRequest.newBuilder()
                .setItem((String) request.getOrDefault("item", "default"))
                .setQuantity(((Number) request.getOrDefault("quantity", 1)).intValue())
                .setCustomer((String) request.getOrDefault("customer", "anonymous"))
                .build();
            CreateOrderResponse response = blockingStub.createOrder(grpcRequest);
            return ResponseEntity.ok(Map.of(
                "orderId", response.getOrderId(),
                "status", response.getStatus()
            ));
        } catch (StatusRuntimeException e) {
            if (e.getStatus().getCode() == io.grpc.Status.Code.UNAVAILABLE) {
                return ResponseEntity.status(503).body(Map.of("error", "gRPC service unavailable"));
            } else if (e.getStatus().getCode() == io.grpc.Status.Code.INVALID_ARGUMENT) {
                return ResponseEntity.status(400).body(Map.of("error", "Invalid request: " + e.getMessage()));
            }
            log.error("gRPC error", e);
            return ResponseEntity.status(500).body(Map.of("error", "Internal error"));
        }
    }

    @GetMapping("/{customer}")
    public ResponseEntity<List<Map<String, String>>> getOrders(@PathVariable String customer) {
        try {
            GetOrdersRequest request = GetOrdersRequest.newBuilder().setCustomer(customer).build();
            List<Map<String, String>> orders = new ArrayList<>();
            java.util.Iterator<Order> iterator = blockingStub.getOrders(request);
            while (iterator.hasNext()) {
                Order order = iterator.next();
                orders.add(Map.of(
                    "orderId", order.getOrderId(),
                    "item", order.getItem(),
                    "quantity", String.valueOf(order.getQuantity()),
                    "status", order.getStatus()
                ));
            }
            return ResponseEntity.ok(orders);
        } catch (StatusRuntimeException e) {
            if (e.getStatus().getCode() == io.grpc.Status.Code.UNAVAILABLE) {
                return ResponseEntity.status(503).body(List.of(Map.of("error", "gRPC service unavailable")));
            } else if (e.getStatus().getCode() == io.grpc.Status.Code.INVALID_ARGUMENT) {
                return ResponseEntity.status(400).body(List.of(Map.of("error", "Invalid request: " + e.getMessage())));
            }
            log.error("gRPC error", e);
            return ResponseEntity.status(500).body(List.of(Map.of("error", "Internal error")));
        }
    }

    @PreDestroy
    public void shutdown() {
        channel.shutdown();
    }
}
