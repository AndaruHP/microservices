const { createOrder, getOrderStatus } = require("../src/orderService");

describe("Saga Service", () => {
  test("should create an order", async () => {
    const order = await createOrder({ itemId: "item_001", quantity: 1, customerEmail: "test@test.com" });
    expect(order).toHaveProperty("orderId");
    expect(order.status).toBe("PENDING");
    expect(order.itemId).toBe("item_001");
  });

  test("should create order with minimal data", async () => {
    const order = await createOrder({ itemId: "item_002" });
    expect(order).toHaveProperty("orderId");
  });

  test("should return null for unknown order", async () => {
    const order = await getOrderStatus("nonexistent");
    expect(order).toBeNull();
  });

  test("should get order status after creation", async () => {
    const created = await createOrder({ itemId: "item_003", quantity: 2 });
    const orderId = created.orderId;

    const order = await getOrderStatus(orderId);
    expect(order).toBeTruthy();
    expect(order.orderId).toBe(orderId);
  });
});
