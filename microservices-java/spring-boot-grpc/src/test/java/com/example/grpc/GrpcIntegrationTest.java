package com.example.grpc;

import com.example.grpc.proto.*;
import com.example.grpc.service.OrderGrpcService;
import io.grpc.inprocess.InProcessChannelBuilder;
import io.grpc.inprocess.InProcessServerBuilder;
import io.grpc.ManagedChannel;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

import static org.junit.jupiter.api.Assertions.*;

class GrpcIntegrationTest {

    private OrderGrpcService orderGrpcService;
    private ManagedChannel channel;
    private io.grpc.Server server;
    private OrderServiceGrpc.OrderServiceBlockingStub blockingStub;
    private OrderServiceGrpc.OrderServiceStub asyncStub;

    @BeforeEach
    void setUp() throws Exception {
        String serverName = InProcessServerBuilder.generateName();

        orderGrpcService = new OrderGrpcService();

        server = InProcessServerBuilder
            .forName(serverName)
            .directExecutor()
            .addService(orderGrpcService)
            .build()
            .start();

        channel = InProcessChannelBuilder
            .forName(serverName)
            .directExecutor()
            .build();

        blockingStub = OrderServiceGrpc.newBlockingStub(channel);
        asyncStub = OrderServiceGrpc.newStub(channel);
    }

    @AfterEach
    void tearDown() throws Exception {
        server.shutdown();
        server.awaitTermination(5, TimeUnit.SECONDS);
        channel.shutdownNow();
        channel.awaitTermination(5, TimeUnit.SECONDS);
    }

    @Test
    void testCreateOrder_UnaryRPC() {
        CreateOrderRequest request = CreateOrderRequest.newBuilder()
            .setItem("Laptop")
            .setQuantity(1)
            .setCustomer("John")
            .build();

        CreateOrderResponse response = blockingStub.createOrder(request);

        assertNotNull(response.getOrderId());
        assertEquals("CREATED", response.getStatus());
        assertTrue(response.getTimestamp() > 0);
    }

    @Test
    void testGetOrders_ServerStreaming() {
        blockingStub.createOrder(CreateOrderRequest.newBuilder()
            .setItem("Phone")
            .setQuantity(2)
            .setCustomer("Alice")
            .build());

        blockingStub.createOrder(CreateOrderRequest.newBuilder()
            .setItem("Tablet")
            .setQuantity(1)
            .setCustomer("Alice")
            .build());

        GetOrdersRequest request = GetOrdersRequest.newBuilder()
            .setCustomer("Alice")
            .build();

        java.util.Iterator<Order> iterator = blockingStub.getOrders(request);
        int count = 0;
        while (iterator.hasNext()) {
            Order order = iterator.next();
            assertEquals("Alice", order.getCustomer());
            count++;
        }

        assertEquals(2, count);
    }

    @Test
    void testBulkCreateOrders_ClientStreaming() throws Exception {
        CountDownLatch latch = new CountDownLatch(1);
        final int[] receivedCount = {0};

        io.grpc.stub.StreamObserver<CreateOrderRequest> requestObserver =
            asyncStub.bulkCreateOrders(new io.grpc.stub.StreamObserver<>() {
                @Override
                public void onNext(BulkCreateResponse response) {
                    receivedCount[0] = response.getTotalCreated();
                }

                @Override
                public void onError(Throwable t) {
                }

                @Override
                public void onCompleted() {
                    latch.countDown();
                }
            });

        for (int i = 0; i < 3; i++) {
            requestObserver.onNext(CreateOrderRequest.newBuilder()
                .setItem("Item" + i)
                .setQuantity(i + 1)
                .setCustomer("BulkCustomer")
                .build());
        }
        requestObserver.onCompleted();

        latch.await(5, TimeUnit.SECONDS);
        assertEquals(3, receivedCount[0]);
    }
}
