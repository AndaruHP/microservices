class EventService {
  constructor() {
    this.events = [];
    this.subscribers = [];
    this.maxEvents = 1000;
    this.intervalId = null;
  }

  start() {
    const types = ["order", "payment", "shipping", "notification"];
    const messages = [
      "Order placed",
      "Payment processed",
      "Item shipped",
      "Email sent",
      "Order confirmed",
      "Payment failed",
      "Delivery delayed",
      "Notification triggered",
    ];

    this.intervalId = setInterval(() => {
      const type = types[Math.floor(Math.random() * types.length)];
      const message = messages[Math.floor(Math.random() * messages.length)];
      const event = {
        id: Date.now() + Math.random(),
        type,
        message,
        timestamp: new Date().toISOString(),
      };

      this.events.push(event);
      if (this.events.length > this.maxEvents) {
        this.events = this.events.slice(-this.maxEvents);
      }

      this.subscribers.forEach((res) => {
        if (!res.writableEnded) {
          res.write(`id: ${event.id}\n`);
          res.write(`type: ${event.type}\n`);
          res.write(`data: ${JSON.stringify(event)}\n\n`);
        }
      });

      console.log(`Event published: [${event.type}] ${event.message}`);
    }, 2000);

    console.log("EventService started - generating events every 2s");
  }

  stop() {
    if (this.intervalId) {
      clearInterval(this.intervalId);
      this.intervalId = null;
    }
    console.log("EventService stopped");
  }

  subscribe(res, typeFilter) {
    res.on("close", () => {
      this.subscribers = this.subscribers.filter((s) => s !== res);
    });

    if (typeFilter) {
      const originalWrite = res.write.bind(res);
      res.write = (chunk) => {
        try {
          const lines = chunk.toString().split("\n");
          const typeLine = lines.find((l) => l.startsWith("type: "));
          if (typeLine && typeLine.replace("type: ", "") === typeFilter) {
            originalWrite(chunk);
          }
        } catch {
          originalWrite(chunk);
        }
      };
    }

    this.subscribers.push(res);
    console.log(`Subscriber added (total: ${this.subscribers.length}, filter: ${typeFilter || "all"})`);
  }

  getRecentEvents(limit) {
    return this.events.slice(-limit);
  }

  getEventCount() {
    return this.events.length;
  }
}

const eventService = new EventService();

function getEventCount() {
  return eventService.getEventCount();
}

module.exports = { eventService, getEventCount };
