const { Order, addOrder, getOrdersByCustomer, getAllOrders, clearOrders } = require("../src/models");

describe("Order model", () => {
  test("should create an order with all fields", () => {
    const order = new Order("1", "alice", "laptop", 1, "2024-01-01T00:00:00Z");
    expect(order.id).toBe("1");
    expect(order.customer).toBe("alice");
    expect(order.item).toBe("laptop");
    expect(order.quantity).toBe(1);
  });
});

describe("Order store", () => {
  beforeEach(() => {
    clearOrders();
  });

  test("addOrder should add an order to the store", () => {
    addOrder({ id: "1", customer: "alice", item: "laptop", quantity: 1, timestamp: "2024-01-01T00:00:00Z" });
    expect(getAllOrders().length).toBe(1);
  });

  test("getOrdersByCustomer should filter orders by customer", () => {
    addOrder({ id: "1", customer: "alice", item: "laptop", quantity: 1, timestamp: "2024-01-01T00:00:00Z" });
    addOrder({ id: "2", customer: "bob", item: "mouse", quantity: 2, timestamp: "2024-01-01T00:00:00Z" });
    const aliceOrders = getOrdersByCustomer("alice");
    expect(aliceOrders.length).toBe(1);
    expect(aliceOrders[0].customer).toBe("alice");
  });
});
