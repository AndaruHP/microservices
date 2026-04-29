const express = require("express");
const { connectKafka } = require("./kafka");
const { startProducer } = require("./producer");
const { startConsumer } = require("./consumer");
const { validateOrder } = require("./models");

const app = express();
app.use(express.json());

let kafkaAdmin = null;

app.post("/orders", async (req, res) => {
  try {
    const validation = validateOrder(req.body);
    if (validation.error) {
      return res.status(400).json({ error: validation.error.message });
    }

    const order = {
      id: Date.now().toString(),
      ...req.body,
      timestamp: new Date().toISOString(),
    };

    await startProducer(order);
    console.log(`[API] Order published: ${order.id}`);

    res.status(201).json({ message: "Order created", order });
  } catch (err) {
    console.error("[API] Error creating order:", err.message);
    res.status(500).json({ error: err.message });
  }
});

app.get("/health", async (req, res) => {
  try {
    const topics = await kafkaAdmin.listTopics();
    res.json({ status: "ok", kafka: true, topics });
  } catch {
    res.status(500).json({ status: "degraded", kafka: false });
  }
});

async function start() {
  try {
    console.log("[Kafka] Connecting...");
    const kafka = await connectKafka();
    kafkaAdmin = kafka.admin();
    await kafkaAdmin.connect();
    console.log("[Kafka] Admin connected");

    await kafkaAdmin.createTopics({
      topics: [{ topic: "order-events", numPartitions: 1 }],
    });
    console.log('[Kafka] Topic "order-events" ready');

    await startConsumer();
    console.log("[Kafka] Consumer started");

    const PORT = process.env.PORT || 8080;
    app.listen(PORT, () => {
      console.log(`[Server] HTTP listening on port ${PORT}`);
    });
  } catch (err) {
    console.error("[Startup] Failed:", err.message);
    process.exit(1);
  }
}

start();

module.exports = app;
