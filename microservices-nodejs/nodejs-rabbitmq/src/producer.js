const { getChannel } = require("./config");

async function startProducer(message) {
  const ch = await getChannel();
  const buffer = Buffer.from(JSON.stringify(message));

  ch.publish(
    "order-exchange",
    message.routingKey || "order.created",
    buffer,
    {
      persistent: true,
      contentType: "application/json",
    }
  );

  console.log(
    `[Producer] Sent message ${message.id} to order-exchange`
  );
}

module.exports = { startProducer };
