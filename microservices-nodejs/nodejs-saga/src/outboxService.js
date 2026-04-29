const outbox = [];

async function publishEvent(event) {
  outbox.push({
    ...event,
    id: `evt_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`,
    published: false,
    createdAt: new Date().toISOString(),
  });

  const entry = outbox[outbox.length - 1];
  console.log(`Outbox: event ${entry.id} added for order ${entry.orderId}`);

  await markPublished(entry.id);
  return entry;
}

async function markPublished(eventId) {
  const entry = outbox.find((e) => e.id === eventId);
  if (entry) {
    entry.published = true;
    entry.publishedAt = new Date().toISOString();
    console.log(`Outbox: event ${eventId} marked as published`);
  }
}

async function getUnpublishedEvents() {
  return outbox.filter((e) => !e.published);
}

async function getOutboxEvents() {
  return outbox;
}

module.exports = { publishEvent, getUnpublishedEvents, getOutboxEvents };
