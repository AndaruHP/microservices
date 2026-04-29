const express = require("express");
const http = require("http");
const { initWebSocket } = require("./websocket");
const { createRoom, deleteRoom, getAllRooms } = require("./room");

const app = express();
app.use(express.json());

const server = http.createServer(app);
initWebSocket(server);

app.post("/rooms", (req, res) => {
  try {
    const { name } = req.body;
    if (!name || typeof name !== "string") {
      return res.status(400).json({ error: '"name" is required' });
    }
    const room = createRoom(name);
    console.log(`[API] Room created: ${name}`);
    res.status(201).json({ message: "Room created", room });
  } catch (err) {
    console.error("[API] Error creating room:", err.message);
    res.status(500).json({ error: err.message });
  }
});

app.get("/rooms", (req, res) => {
  const rooms = getAllRooms();
  res.json({ rooms });
});

app.delete("/rooms/:name", (req, res) => {
  try {
    const { name } = req.params;
    deleteRoom(name);
    console.log(`[API] Room deleted: ${name}`);
    res.json({ message: "Room deleted", name });
  } catch (err) {
    console.error("[API] Error deleting room:", err.message);
    res.status(500).json({ error: err.message });
  }
});

app.get("/health", (req, res) => {
  res.json({ status: "ok" });
});

const PORT = process.env.PORT || 8082;
server.listen(PORT, () => {
  console.log(`[Server] HTTP + WS listening on port ${PORT}`);
});

module.exports = { app, server };
