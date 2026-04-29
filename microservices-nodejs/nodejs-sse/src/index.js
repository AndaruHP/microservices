const express = require("express");
const { startEventStream, handleEventStreamByType } = require("./sseHandler");
const { getEventCount } = require("./eventService");

const app = express();
app.use(express.json());

app.get("/stream/events", startEventStream);
app.get("/stream/events/:type", handleEventStreamByType);

app.get("/events", (_req, res) => {
  const { eventService } = require("./eventService");
  res.json(eventService.getRecentEvents(50));
});

app.get("/events/count", (_req, res) => {
  res.json({ count: getEventCount() });
});

const PORT = 8085;
app.listen(PORT, () => {
  console.log(`SSE server running on http://localhost:${PORT}`);
});
