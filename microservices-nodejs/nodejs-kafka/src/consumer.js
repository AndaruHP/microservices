const { Kafka } = require("kafkajs");

let consumer = null;

async function startConsumer() {
  const kafka = new Kafka({
    clientId: "order-consumer",
    brokers: [process.env.KAFKA_BROKER || "localhost:9092"],
  });

  consumer = kafka.consumer({ groupId: "order-group" });
  await consumer.connect();
  console.log("[Consumer] Connected");

  await consumer.subscribe({ topic: "order-events", fromBeginning: true });
  console.log('[Consumer] Subscribed to "order-events"');

  await consumer.run({
    eachMessage: async ({ topic, partition, message }) => {
      const order = JSON.parse(message.value.toString());
      console.log(
        `[Consumer] Received order ${order.id} from partition ${partition}:`,
        order.item
      );
    },
  });
}

async function disconnectConsumer() {
  if (consumer) {
    await consumer.disconnect();
    console.log("[Consumer] Disconnected");
  }
}

module.exports = { startConsumer, disconnectConsumer };
