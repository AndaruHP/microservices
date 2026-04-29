package com.example.websocket;

import com.example.websocket.model.ChatMessage;
import com.fasterxml.jackson.databind.ObjectMapper;
import org.junit.jupiter.api.Test;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.boot.test.web.server.LocalServerPort;
import org.springframework.http.ResponseEntity;
import org.springframework.messaging.simp.stomp.*;
import org.springframework.web.client.RestTemplate;
import org.springframework.web.socket.client.standard.StandardWebSocketClient;
import org.springframework.web.socket.messaging.WebSocketStompClient;

import java.lang.reflect.Type;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

import static org.junit.jupiter.api.Assertions.*;

@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
class WebSocketIntegrationTest {

    @LocalServerPort
    private int port;

    @Test
    void contextLoads() {
        assertTrue(port > 0, "Server should be running on a random port");
    }

    @Test
    void testRoomManagementEndpoints() {
        RestTemplate restTemplate = new RestTemplate();
        String baseUrl = "http://localhost:" + port + "/rooms";

        ResponseEntity<String> createResponse = restTemplate.postForEntity(baseUrl, "test-room", String.class);
        assertEquals(200, createResponse.getStatusCode().value());
        assertEquals("test-room", createResponse.getBody());

        ResponseEntity<String[]> roomsResponse = restTemplate.getForEntity(baseUrl, String[].class);
        assertEquals(200, roomsResponse.getStatusCode().value());
        assertTrue(roomsResponse.getBody() != null && roomsResponse.getBody().length > 0);

        restTemplate.delete(baseUrl + "/test-room");

        ResponseEntity<String[]> afterDelete = restTemplate.getForEntity(baseUrl, String[].class);
        assertEquals(200, afterDelete.getStatusCode().value());
        if (afterDelete.getBody() != null) {
            assertFalse(java.util.Arrays.asList(afterDelete.getBody()).contains("test-room"));
        }
    }

    @Test
    void testWebSocketMessageHandling() throws Exception {
        String roomId = "test-room-" + System.currentTimeMillis();
        String topic = "/topic/room/" + roomId;

        WebSocketStompClient stompClient = new WebSocketStompClient(new StandardWebSocketClient());

        final String[] receivedContent = new String[1];
        final String[] receivedSender = new String[1];
        CountDownLatch messageLatch = new CountDownLatch(1);

        StompSession subscriber = stompClient.connect("ws://localhost:" + port + "/ws/websocket", new StompSessionHandlerAdapter() {}).get(5, TimeUnit.SECONDS);

        CountDownLatch subscribeLatch = new CountDownLatch(1);
        subscriber.subscribe(topic, new StompFrameHandler() {
            @Override
            public Type getPayloadType(StompHeaders headers) {
                return byte[].class;
            }

            @Override
            public void handleFrame(StompHeaders headers, Object payload) {
                byte[] bytes = (byte[]) payload;
                String json = new String(bytes, StandardCharsets.UTF_8);
                try {
                    ObjectMapper mapper = new ObjectMapper();
                    ChatMessage msg = mapper.readValue(json, ChatMessage.class);
                    if (msg.type() == ChatMessage.Type.MESSAGE) {
                        receivedContent[0] = msg.content();
                        receivedSender[0] = msg.sender();
                        messageLatch.countDown();
                    }
                } catch (Exception e) {
                    throw new RuntimeException(e);
                }
                subscribeLatch.countDown();
            }
        });
        subscribeLatch.await(5, TimeUnit.SECONDS);

        StompSession sender = stompClient.connect("ws://localhost:" + port + "/ws/websocket", new StompSessionHandlerAdapter() {}).get(5, TimeUnit.SECONDS);

        ObjectMapper mapper = new ObjectMapper();
        String jsonPayload = mapper.writeValueAsString(
            new ChatMessage(roomId, "tester", "hello world", ChatMessage.Type.MESSAGE)
        );

        StompHeaders sendHeaders = new StompHeaders();
        sendHeaders.setDestination("/app/chat/" + roomId);
        sendHeaders.setContentType(org.springframework.util.MimeType.valueOf("application/json"));
        sender.send(sendHeaders, jsonPayload.getBytes(StandardCharsets.UTF_8));

        boolean received = messageLatch.await(5, TimeUnit.SECONDS);
        assertTrue(received, "Should have received a message within timeout");
        assertEquals("hello world", receivedContent[0]);
        assertEquals("tester", receivedSender[0]);

        subscriber.disconnect();
        sender.disconnect();
    }
}
