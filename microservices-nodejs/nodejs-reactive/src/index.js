const express = require('express');
const { Readable } = require('stream');
const userService = require('./userService');
const repository = require('./repository');
const { User } = require('./models');

const app = express();
app.use(express.json());

const PORT = 8090;

app.post('/users', async (req, res) => {
  try {
    const { name, email, age } = req.body;
    const user = new User(name, email, age);
    const errors = user.validate();
    if (errors.length > 0) {
      return res.status(400).json({ errors });
    }
    const created = await userService.createUser(name, email, age);
    res.status(201).json(created);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    if (error.code === '23505') {
      return res.status(409).json({ error: 'Email already exists' });
    }
    res.status(500).json({ error: error.message });
  }
});

app.get('/users', async (req, res) => {
  try {
    const users = await userService.getAllUsers();
    res.json(users);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.put('/users/:id', async (req, res) => {
  try {
    const { id } = req.params;
    const { name, email, age } = req.body;
    const updated = await userService.updateUser(id, name, email, age);
    if (!updated) {
      return res.status(404).json({ error: 'User not found' });
    }
    res.json(updated);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.delete('/users/:id', async (req, res) => {
  try {
    const { id } = req.params;
    const deleted = await userService.deleteUser(id);
    if (!deleted) {
      return res.status(404).json({ error: 'User not found' });
    }
    res.json(deleted);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.get('/users/search', async (req, res) => {
  try {
    const { q } = req.query;
    if (!q) {
      return res.status(400).json({ error: 'Query parameter "q" is required' });
    }
    const users = await userService.searchUsers(q);
    res.json(users);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.get('/users/stream', async (req, res) => {
  try {
    res.setHeader('Content-Type', 'application/x-ndjson');
    res.setHeader('Transfer-Encoding', 'chunked');

    const { rows } = await repository.getUserStream();
    const stream = Readable.from(rows);

    stream.on('data', (user) => {
      res.write(JSON.stringify(user) + '\n');
    });

    stream.on('end', () => {
      res.end();
    });

    stream.on('error', (error) => {
      console.error(`[Stream] Error: ${error.message}`);
      res.status(500).json({ error: error.message });
    });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.get('/users/count', async (req, res) => {
  try {
    const count = await userService.getUserCount();
    res.json({ count });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/users/bulk', async (req, res) => {
  try {
    const { users } = req.body;
    if (!Array.isArray(users) || users.length === 0) {
      return res.status(400).json({ error: 'Users array is required' });
    }

    const validated = users.map(u => {
      const user = new User(u.name, u.email, u.age);
      const errors = user.validate();
      if (errors.length > 0) {
        throw new Error(`Invalid user: ${errors.join(', ')}`);
      }
      return u;
    });

    const created = await userService.bulkCreateUsers(validated);
    res.status(201).json(created);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.listen(PORT, async () => {
  try {
    await repository.initialize();
    console.log(`Reactive server running on port ${PORT}`);
  } catch (error) {
    console.error(`Failed to initialize: ${error.message}`);
    process.exit(1);
  }
});

module.exports = app;
