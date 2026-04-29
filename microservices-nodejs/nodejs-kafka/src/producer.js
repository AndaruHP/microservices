const { Kafka } = require("kafkajs");

let kafka = null;
let producer = null;

async function connectKafka() {
  kafka = new Kafka({
    clientId: "order-service",
    brokers: [process.env.KAFKA_BROKER || "localhost:9092"],
  });
  return kafka;
}

async function getProducer() {
  if (producer) return producer;
  if (!kafka) await connectKafka();
  producer = kafka.producer();
  await producer.connect();
  console.log("[Producer] Connected");
  return producer;
}

async function startProducer(order) {
  const p = await getProducer();
  await p.send({
    topic: "order-events",
    messages: [
      {
        key: order.id,
        value: JSON.stringify(order),
      },
    ],
  });
  console.log(`[Producer] Sent order ${order.id} to order-events`);
}

async function disconnectProducer() {
  if (producer) {
    await producer.disconnect();
    console.log("[Producer] Disconnected");
  }
}

module.exports = { connectKafka, startProducer, disconnectProducer };
