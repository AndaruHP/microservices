const { Readable } = require('stream');
const { pool } = require('./repository');
const userService = require('./userService');

async function getAllUsers(req, res) {
  try {
    const users = await userService.getAllUsers();
    res.json(users);
  } catch (err) {
    console.error('[Handler] GET /users Error:', err.message);
    res.status(500).json({ error: err.message });
  }
}

async function createUser(req, res) {
  try {
    const { name, email, age } = req.body;
    if (!name || !email) {
      return res.status(400).json({ error: 'name and email are required' });
    }
    const user = await userService.createUser(name, email, age);
    res.status(201).json(user);
  } catch (err) {
    console.error('[Handler] POST /users Error:', err.message);
    res.status(500).json({ error: err.message });
  }
}

async function updateUser(req, res) {
  try {
    const { id } = req.params;
    const { name, email, age } = req.body;
    if (!name || !email) {
      return res.status(400).json({ error: 'name and email are required' });
    }
    const user = await userService.updateUser(id, name, email, age);
    if (!user) {
      return res.status(404).json({ error: 'User not found' });
    }
    res.json(user);
  } catch (err) {
    console.error('[Handler] PUT /users/:id Error:', err.message);
    res.status(500).json({ error: err.message });
  }
}

async function deleteUser(req, res) {
  try {
    const { id } = req.params;
    const user = await userService.deleteUser(id);
    if (!user) {
      return res.status(404).json({ error: 'User not found' });
    }
    res.json({ deleted: true, user });
  } catch (err) {
    console.error('[Handler] DELETE /users/:id Error:', err.message);
    res.status(500).json({ error: err.message });
  }
}

async function searchUsers(req, res) {
  try {
    const { name } = req.query;
    if (!name) {
      return res.status(400).json({ error: 'name query parameter is required' });
    }
    const users = await userService.searchUsers(name);
    res.json(users);
  } catch (err) {
    console.error('[Handler] GET /users/search Error:', err.message);
    res.status(500).json({ error: err.message });
  }
}

async function streamUsers(req, res) {
  try {
    res.setHeader('Content-Type', 'application/x-ndjson');
    const users = await userService.getAllUsers();
    for (const user of users) {
      res.write(JSON.stringify(user) + '\n');
    }
    res.end();
  } catch (err) {
    console.error('[Handler] GET /users/stream Error:', err.message);
    res.status(500).json({ error: err.message });
  }
}

async function getUserCount(req, res) {
  try {
    const count = await userService.getUserCount();
    res.json({ count });
  } catch (err) {
    console.error('[Handler] GET /users/count Error:', err.message);
    res.status(500).json({ error: err.message });
  }
}

async function bulkCreateUsers(req, res) {
  try {
    const { users } = req.body;
    if (!Array.isArray(users) || users.length === 0) {
      return res.status(400).json({ error: 'users array is required' });
    }
    const created = await userService.bulkCreateUsers(users);
    res.status(201).json(created);
  } catch (err) {
    console.error('[Handler] POST /users/bulk Error:', err.message);
    res.status(500).json({ error: err.message });
  }
}

module.exports = {
  getAllUsers,
  createUser,
  updateUser,
  deleteUser,
  searchUsers,
  streamUsers,
  getUserCount,
  bulkCreateUsers
};
