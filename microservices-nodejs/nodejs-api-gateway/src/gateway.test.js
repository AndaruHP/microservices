const { CircuitBreaker } = require("../src/middleware");

describe("Circuit Breaker", () => {
  test("should start in CLOSED state", () => {
    const cb = new CircuitBreaker("test");
    expect(cb.getState()).toBe("CLOSED");
  });

  test("should execute successfully", async () => {
    const cb = new CircuitBreaker("test");
    const result = await cb.execute(() => Promise.resolve("ok"));
    expect(result).toBe("ok");
  });

  test("should open after threshold failures", async () => {
    const cb = new CircuitBreaker("test", 3, 1000);

    for (let i = 0; i < 3; i++) {
      try {
        await cb.execute(() => Promise.reject(new Error("fail")));
      } catch {
        // expected
      }
    }

    expect(cb.getState()).toBe("OPEN");
  });

  test("should throw when circuit is OPEN", async () => {
    const cb = new CircuitBreaker("test", 1, 5000);

    try {
      await cb.execute(() => Promise.reject(new Error("fail")));
    } catch {
      // expected
    }

    await expect(cb.execute(() => Promise.resolve("ok"))).rejects.toThrow("Circuit breaker OPEN");
  });

  test("should reset to CLOSED after timeout", async () => {
    const cb = new CircuitBreaker("test", 1, 100);

    try {
      await cb.execute(() => Promise.reject(new Error("fail")));
    } catch {
      // expected
    }

    expect(cb.getState()).toBe("OPEN");

    await new Promise((r) => setTimeout(r, 150));

    const result = await cb.execute(() => Promise.resolve("ok"));
    expect(result).toBe("ok");
    expect(cb.getState()).toBe("CLOSED");
  });
});
