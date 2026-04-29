package com.example.sse.model;

import java.time.Instant;

public record Event(
    String id,
    String type,
    String data,
    Instant timestamp
) {
    public enum Type {
        PRICE_UPDATE, ORDER_STATUS, SYSTEM_ALERT, USER_ACTIVITY
    }
}
