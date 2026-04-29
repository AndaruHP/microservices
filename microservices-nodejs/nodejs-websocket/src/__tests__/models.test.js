const { Room, ChatMessage } = require("../src/models");

describe("Room model", () => {
  test("should create a room with name and empty clients", () => {
    const room = new Room("general");
    expect(room.name).toBe("general");
    expect(room.clients.size).toBe(0);
  });
});

describe("ChatMessage model", () => {
  test("should create a chat message", () => {
    const msg = new ChatMessage("message", "general", "alice", "hello", new Date().toISOString());
    expect(msg.type).toBe("message");
    expect(msg.room).toBe("general");
    expect(msg.username).toBe("alice");
    expect(msg.content).toBe("hello");
  });
});
