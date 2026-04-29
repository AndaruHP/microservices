const { Order } = require("../src/models");

describe("Order model", () => {
  test("should create an order with all fields", () => {
    const order = new Order("1", "laptop", "2024-01-01T00:00:00Z");
    expect(order.id).toBe("1");
    expect(order.item).toBe("laptop");
    expect(order.timestamp).toBe("2024-01-01T00:00:00Z");
  });
});
