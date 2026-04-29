const express = require("express");
const { connectRabbitMQ, closeConnection } = require("./config");
const { startProducer } = require("./producer");
const { startConsumer } = require("./consumer");
const { startDLQConsumer } = require("./dlq");

const app = express();
app.use(express.json());

app.post("/messages", async (req, res) => {
  try {
    const { content } = req.body;
    if (!content || typeof content !== "string") {
      return res.status(400).json({ error: '"content" is required' });
    }

    const message = {
      id: Date.now().toString(),
      content,
      timestamp: new Date().toISOString(),
      routingKey: "order.created",
    };

    await startProducer(message);
    console.log(`[API] Message published: ${message.id}`);

    res.status(201).json({ message: "Message sent", data: message });
  } catch (err) {
    console.error("[API] Error:", err.message);
    res.status(500).json({ error: err.message });
  }
});

app.get("/health", async (req, res) => {
  try {
    const connection = await connectRabbitMQ();
    if (connection && connection.channel) {
      return res.json({ status: "ok", rabbitmq: true });
    }
    res.status(500).json({ status: "error", rabbitmq: false });
  } catch {
    res.status(500).json({ status: "degraded", rabbitmq: false });
  }
});

async function start() {
  try {
    console.log("[RabbitMQ] Connecting...");
    const connection = await connectRabbitMQ();

    await startDLQConsumer();
    console.log("[RabbitMQ] DLQ consumer started");

    await startConsumer();
    console.log("[RabbitMQ] Consumer started");

    const PORT = process.env.PORT || 8081;
    app.listen(PORT, () => {
      console.log(`[Server] HTTP listening on port ${PORT}`);
    });
  } catch (err) {
    console.error("[Startup] Failed:", err.message);
    process.exit(1);
  }
}

process.on("SIGINT", async () => {
  await closeConnection();
  process.exit(0);
});

start();

module.exports = app;
