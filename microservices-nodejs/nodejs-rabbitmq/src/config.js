const amqp = require("amqplib");

const RABBITMQ_URL = process.env.RABBITMQ_URL || "amqp://localhost:5672";

let connection = null;
let channel = null;

async function connectRabbitMQ() {
  if (connection && connection.channel) return connection;

  connection = await amqp.connect(RABBITMQ_URL);
  console.log("[RabbitMQ] Connected");

  channel = await connection.createChannel();
  connection.channel = channel;

  await channel.assertExchange("order-exchange", "topic", { durable: true });
  console.log('[RabbitMQ] Exchange "order-exchange" ready');

  await channel.assertQueue("order-queue", {
    durable: true,
    deadLetterExchange: "dlx-exchange",
    deadLetterRoutingKey: "dlq.order",
    messageTtl: 10000,
  });
  console.log('[RabbitMQ] Queue "order-queue" ready');

  await channel.bindQueue("order-queue", "order-exchange", "order.*");
  console.log('[RabbitMQ] Queue bound to exchange with "order.*"');

  await channel.assertExchange("dlx-exchange", "topic", { durable: true });
  console.log('[RabbitMQ] DLX exchange "dlx-exchange" ready');

  await channel.assertQueue("dlq-queue", { durable: true });
  console.log('[RabbitMQ] DLQ queue "dlq-queue" ready');

  await channel.bindQueue("dlq-queue", "dlx-exchange", "dlq.*");
  console.log('[RabbitMQ] DLQ bound with "dlq.*"');

  return connection;
}

async function getChannel() {
  if (!channel) await connectRabbitMQ();
  return channel;
}

async function closeConnection() {
  if (channel) await channel.close();
  if (connection) await connection.close();
  console.log("[RabbitMQ] Connection closed");
}

module.exports = { connectRabbitMQ, getChannel, closeConnection };
