package com.example.saga.event;

public class OrderEvents {
    public static final String ORDER_CREATED = "order.created";
    public static final String ORDER_APPROVED = "order.approved";
    public static final String ORDER_PAID = "order.paid";
    public static final String ORDER_SHIPPED = "order.shipped";
    public static final String ORDER_CANCELLED = "order.cancelled";
    public static final String ORDER_FAILED = "order.failed";
    public static final String ORDER_COMPENSATE_PAYMENT = "order.compensate.payment";
    public static final String ORDER_COMPENSATE_APPROVAL = "order.compensate.approval";
}
