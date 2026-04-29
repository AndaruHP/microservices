const { eventService } = require("./eventService");

function startEventStream(req, res) {
  console.log("SSE stream opened (all events)");

  res.writeHead(200, {
    "Content-Type": "text/event-stream",
    "Cache-Control": "no-cache",
    Connection: "keep-alive",
    "X-Accel-Buffering": "no",
  });

  res.write(": connected\n\n");

  eventService.subscribe(res, null);

  req.on("close", () => {
    console.log("SSE stream closed (all events)");
  });
}

function handleEventStreamByType(req, res) {
  const type = req.params.type;
  console.log(`SSE stream opened (type: ${type})`);

  res.writeHead(200, {
    "Content-Type": "text/event-stream",
    "Cache-Control": "no-cache",
    Connection: "keep-alive",
    "X-Accel-Buffering": "no",
  });

  res.write(`: connected (filter: ${type})\n\n`);

  eventService.subscribe(res, type);

  req.on("close", () => {
    console.log(`SSE stream closed (type: ${type})`);
  });
}

module.exports = { startEventStream, handleEventStreamByType };
