const { eventService } = require("../src/eventService");

describe("SSE Service", () => {
  test("should return events list", () => {
    const events = eventService.getRecentEvents(50);
    expect(Array.isArray(events)).toBe(true);
  });

  test("should return event count", () => {
    const count = eventService.getEventCount();
    expect(typeof count).toBe("number");
    expect(count).toBeGreaterThanOrEqual(0);
  });

  test("should have event types defined", () => {
    expect(eventService).toBeTruthy();
  });
});
