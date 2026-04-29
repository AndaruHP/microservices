const { Message } = require("../src/models");

describe("Message model", () => {
  test("should create a message with all fields", () => {
    const msg = new Message("1", "test order", "2024-01-01T00:00:00Z");
    expect(msg.id).toBe("1");
    expect(msg.content).toBe("test order");
    expect(msg.timestamp).toBe("2024-01-01T00:00:00Z");
  });
});
