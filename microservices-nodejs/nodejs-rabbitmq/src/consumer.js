const { getChannel } = require("./config");

async function startConsumer() {
  const ch = await getChannel();
  await ch.prefetch(1);

  console.log('[Consumer] Waiting for messages in "order-queue"...');

  ch.consume("order-queue", async (msg) => {
    if (!msg) return;

    try {
      const content = JSON.parse(msg.content.toString());
      console.log(
        `[Consumer] Processed message ${content.id}: ${content.content}`
      );
      ch.ack(msg);
    } catch (err) {
      console.error(`[Consumer] Error processing:`, err.message);
      ch.nack(msg, false, false);
    }
  });
}

module.exports = { startConsumer };
