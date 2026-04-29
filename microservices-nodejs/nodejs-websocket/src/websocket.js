const { WebSocketServer } = require("ws");
const { getRoom, joinRoom, leaveRoom, getRoomClients, broadcastToRoom } = require("./room");

let wss = null;

function initWebSocket(server) {
  wss = new WebSocketServer({ server, path: "/ws" });
  console.log("[WebSocket] Server initialized on /ws");

  wss.on("connection", (ws, req) => {
    const url = new URL(req.url, `http://${req.headers.host}`);
    const roomName = url.searchParams.get("room") || "general";
    const clientId = Date.now().toString() + Math.random().toString(36).slice(2);

    ws.clientId = clientId;
    ws.room = roomName;

    joinRoom(roomName, ws);
    console.log(`[WS] Client ${clientId} joined room "${roomName}"`);

    ws.send(JSON.stringify({
      type: "system",
      message: `Joined room: ${roomName}`,
      clientId,
    }));

    broadcastToRoom(roomName, {
      type: "user_joined",
      message: `Client ${clientId} joined`,
      room: roomName,
    });

    ws.on("message", (data) => {
      try {
        const msg = JSON.parse(data.toString());
        console.log(`[WS] Message from ${clientId} in "${roomName}":`, msg.content);

        broadcastToRoom(ws.room, {
          type: "message",
          clientId: ws.clientId,
          content: msg.content || "",
          room: ws.room,
          timestamp: new Date().toISOString(),
        });
      } catch (err) {
        console.error("[WS] Parse error:", err.message);
        ws.send(JSON.stringify({ type: "error", message: "Invalid JSON" }));
      }
    });

    ws.on("close", () => {
      console.log(`[WS] Client ${clientId} left room "${roomName}"`);
      leaveRoom(roomName, ws);
      broadcastToRoom(roomName, {
        type: "user_left",
        message: `Client ${clientId} left`,
        room: roomName,
      });
    });

    ws.on("error", (err) => {
      console.error(`[WS] Error for client ${clientId}:`, err.message);
    });
  });
}

module.exports = { initWebSocket, wss };
