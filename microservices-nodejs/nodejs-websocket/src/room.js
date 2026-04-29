const rooms = new Map();

function createRoom(name) {
  if (!rooms.has(name)) {
    rooms.set(name, new Set());
    console.log(`[Room] Created: ${name}`);
  }
  return { name, clients: rooms.get(name).size };
}

function deleteRoom(name) {
  const room = rooms.get(name);
  if (room) {
    room.forEach((ws) => {
      ws.close(1000, "Room deleted");
    });
    rooms.delete(name);
    console.log(`[Room] Deleted: ${name}`);
  }
}

function getRoom(name) {
  return rooms.get(name) || null;
}

function joinRoom(name, ws) {
  if (!rooms.has(name)) {
    createRoom(name);
  }
  rooms.get(name).add(ws);
}

function leaveRoom(name, ws) {
  const room = rooms.get(name);
  if (room) {
    room.delete(ws);
    if (room.size === 0) {
      rooms.delete(name);
    }
  }
}

function getRoomClients(name) {
  return rooms.get(name) || new Set();
}

function broadcastToRoom(name, message) {
  const room = rooms.get(name);
  if (!room) return;

  const data = JSON.stringify(message);
  room.forEach((ws) => {
    if (ws.readyState === 1) {
      ws.send(data);
    }
  });
}

function getAllRooms() {
  const result = [];
  rooms.forEach((clients, name) => {
    result.push({ name, clients: clients.size });
  });
  return result;
}

module.exports = {
  createRoom,
  deleteRoom,
  getRoom,
  joinRoom,
  leaveRoom,
  getRoomClients,
  broadcastToRoom,
  getAllRooms,
};
