const { getUnpublishedEvents } = require("./outboxService");

async function startEventListener() {
  console.log("Event listener started - polling outbox every 5s");

  setInterval(async () => {
    try {
      const events = await getUnpublishedEvents();
      if (events.length > 0) {
        console.log(`Event listener: ${events.length} unpublished events found`);
      }
    } catch (err) {
      console.error("Event listener error:", err.message);
    }
  }, 5000);
}

module.exports = { startEventListener };
