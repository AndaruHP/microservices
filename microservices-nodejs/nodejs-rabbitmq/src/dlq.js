const { getChannel } = require("./config");

async function startDLQConsumer() {
  const ch = await getChannel();

  console.log('[DLQ] Waiting for dead-letter messages in "dlq-queue"...');

  ch.consume("dlq-queue", async (msg) => {
    if (!msg) return;

    try {
      const content = JSON.parse(msg.content.toString());
      console.log(
        `[DLQ] Received dead-letter message ${content.id}: ${content.content}`
      );
      ch.ack(msg);
    } catch (err) {
      console.error(`[DLQ] Error:`, err.message);
      ch.ack(msg);
    }
  });
}

module.exports = { startDLQConsumer };
